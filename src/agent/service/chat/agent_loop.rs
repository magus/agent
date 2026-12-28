use super::conversation::Conversation;
use super::model_request::{model_device, model_request};
use super::response_preview::ResponsePreview;
use crate::devices::{ToolCaller, ToolOutcome, ToolStatus, WorkspaceTools};
use crate::protocol::Target;
use crate::protocol::ToolName;
use crate::protocol::{ConversationView, Entry, ToolRequest};
use crate::service::ServiceStore;
use crate::service::chatgpt::ChatGptClient;
use serde_json::{Value, json};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

pub(crate) struct AgentLoop {
    pub client: Arc<ChatGptClient>,
    pub devices: Arc<WorkspaceTools>,
    pub(super) conversation: Mutex<Conversation>,
    pub(super) directory: PathBuf,
    pub(super) running: AtomicBool,
    pub(super) stopped: AtomicBool,
    pub(super) execution: Mutex<()>,
    policy: Arc<ServiceStore>,
    id: String,
    pub(super) local: Target,
    pub(super) revision: AtomicU64,
    pub(super) run_id: AtomicU64,
    response_preview: Mutex<ResponsePreview>,
}

impl AgentLoop {
    pub fn load(
        client: Arc<ChatGptClient>,
        devices: Arc<WorkspaceTools>,
        directory: PathBuf,
        policy: Arc<ServiceStore>,
        id: String,
    ) -> io::Result<Arc<Self>> {
        let is_new = !directory.join("conversation.json").exists();
        let mut conversation = Conversation::load(&directory)?;
        if is_new {
            let settings = policy.get(&id)?.model_settings;
            conversation.model = settings.model;
            conversation.reasoning_effort = settings.reasoning_effort;
        }
        let local = devices.local_device();
        conversation.id = id.clone();
        conversation.save(&directory)?;
        let agent = Arc::new(Self {
            client,
            devices,
            local,
            policy,
            id,
            execution: Mutex::new(()),
            conversation: Mutex::new(conversation),
            directory,
            running: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            revision: AtomicU64::new(0),
            run_id: AtomicU64::new(0),
            response_preview: Mutex::new(ResponsePreview::default()),
        });
        Ok(agent)
    }

    pub fn allowed_device_list(&self) -> Vec<Target> {
        self.devices.allowed_devices(&self.stopping_caller())
    }

    /// Starts nothing after the user stops the task. The access check holds a lock until the
    /// request is on its way, so a stop always reaches the Mac after the work it stops.
    fn caller(self: &Arc<Self>) -> ToolCaller {
        let agent = self.clone();
        ToolCaller {
            send_with_access: Arc::new(move |device, send| {
                agent.policy.with_target_access(&agent.id, device, || {
                    agent.check_stopped()?;
                    send()
                })
            }),
            ..self.stopping_caller()
        }
    }

    /// The same caller, still able to cancel and check after a stop.
    fn stopping_caller(&self) -> ToolCaller {
        let policy = self.policy.clone();
        let conversation = self.id.clone();
        ToolCaller {
            id: format!("chat-{conversation}"),
            send_with_access: Arc::new(move |device, send| {
                policy.with_target_access(&conversation, device, send)
            }),
            uses_transfers: true,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }

    pub fn view(&self) -> ConversationView {
        let conversation = self.conversation.lock().unwrap();
        let mut entry_list = conversation.entry_list.clone();
        self.response_preview
            .lock()
            .unwrap()
            .append_to(&mut entry_list);
        ConversationView {
            id: conversation.id.clone(),
            model: conversation.model.clone(),
            reasoning_effort: conversation.reasoning_effort.clone(),
            status: conversation.status.clone(),
            entry_list,
        }
    }

    pub fn running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn set_model_settings(&self, settings: crate::protocol::ModelSettings) -> io::Result<()> {
        let _execution = self.execution.lock().unwrap();
        self.change(|conversation| {
            conversation.model = settings.model;
            conversation.reasoning_effort = settings.reasoning_effort;
            Ok(())
        })
    }

    pub fn start(
        self: &Arc<Self>,
        sender: Target,
        message_id: String,
        prompt: String,
        mut settings: crate::protocol::ModelSettings,
    ) -> io::Result<()> {
        uuid::Uuid::parse_str(&message_id).map_err(io::Error::other)?;
        let _execution = self.execution.lock().unwrap();
        if self
            .conversation
            .lock()
            .unwrap()
            .has_message(&message_id, &sender, &prompt)?
        {
            return Ok(());
        }
        if prompt.trim().is_empty() {
            return Err(io::Error::other("Enter a prompt."));
        }
        if self.running.swap(true, Ordering::SeqCst) {
            return Err(io::Error::other("A task is already running."));
        }
        let result = self.change(|conversation| {
            conversation.skip_button_questions();
            if conversation.pending() {
                return Err(io::Error::other(
                    "Retrieve pending tool results before sending another prompt.",
                ));
            }
            if !settings.model.is_empty() {
                conversation.model = settings.model.clone();
                conversation.reasoning_effort = settings.reasoning_effort.clone();
            } else {
                settings.model = conversation.model.clone();
                settings.reasoning_effort = conversation.reasoning_effort.clone();
            }
            conversation.status = "Running".into();
            conversation.add_user_message(sender, message_id, &prompt);
            Ok(())
        });
        if let Err(error) = result {
            self.running.store(false, Ordering::SeqCst);
            return Err(error);
        }
        // The transcript already contains the receipt. A catalog write failure cannot reject it.
        if let Err(error) = self.policy.record_user_message(&self.id, &prompt) {
            eprintln!("Could not update conversation activity. {error}");
        }

        self.spawn_response(settings);
        Ok(())
    }

    pub fn answer(self: &Arc<Self>, sender: &Target, id: &str, label: &str) -> io::Result<()> {
        self.answer_with(sender, id, label, |settings| self.spawn_response(settings))
    }

    fn answer_with(
        &self,
        sender: &Target,
        id: &str,
        label: &str,
        resume_response: impl FnOnce(crate::protocol::ModelSettings),
    ) -> io::Result<()> {
        let _execution = self.execution.lock().unwrap();
        let mut resume = None;
        self.change(|conversation| {
            if conversation.select_button(id, label, sender)? {
                if self.running() {
                    return Err(io::Error::other("Wait for the current response to finish"));
                }
                resume = Some(crate::protocol::ModelSettings {
                    model: conversation.model.clone(),
                    reasoning_effort: conversation.reasoning_effort.clone(),
                });
            }
            Ok(())
        })?;
        if let Some(settings) = resume {
            self.running.store(true, Ordering::SeqCst);
            resume_response(settings);
        }
        Ok(())
    }

    fn spawn_response(self: &Arc<Self>, settings: crate::protocol::ModelSettings) {
        self.run_id.fetch_add(1, Ordering::SeqCst);
        self.stopped.store(false, Ordering::SeqCst);
        let agent = self.clone();
        std::thread::spawn(move || {
            let result = agent.respond_to_prompt(settings);
            agent.finish_response(result);
            let _ = agent.change(|conversation| {
                conversation.finish_unsubmitted_calls();
                Ok(())
            });
            agent.running.store(false, Ordering::SeqCst);
        });
    }

    fn respond_to_prompt(
        self: &Arc<Self>,
        mut settings: crate::protocol::ModelSettings,
    ) -> io::Result<()> {
        if settings.model.is_empty() {
            self.check_stopped()?;
            let model = self
                .client
                .model_list()?
                .into_iter()
                .next()
                .ok_or_else(|| io::Error::other("ChatGPT returned no available models."))?;
            settings.model = model;
            self.change(|conversation| {
                if conversation.model.is_empty() {
                    conversation.model = settings.model.clone();
                }
                Ok(())
            })?;
        }

        self.run(settings, |request, operation, preview| {
            self.request_response(request, operation, preview)
        })
    }

    pub fn stop(self: &Arc<Self>) {
        self.stopped.store(true, Ordering::SeqCst);
        let agent = self.clone();
        std::thread::spawn(move || {
            // A command can outlive the call that started it.
            for request in agent.tool_requests(|request| request.status == "running") {
                let arguments = json!({"handle": request.tool["handle"]});
                let caller = agent.stopping_caller();
                let outcome = agent.devices.call(&caller, ToolName::Cancel, arguments);
                if let Err(error) = agent.update_tool_entry(&request.id, &outcome) {
                    eprintln!("Could not save a stopped tool. {error}");
                }
            }
        });
    }

    pub fn retrieve(self: &Arc<Self>) -> io::Result<()> {
        let _execution = self.execution.lock().unwrap();
        if self.running.swap(true, Ordering::SeqCst) {
            return Err(io::Error::other("Wait for the current task to stop."));
        }
        let agent = self.clone();
        std::thread::spawn(move || {
            let result = (|| {
                for request in agent.tool_requests(|request| !request.finished) {
                    let arguments = json!({"handle": request.tool["handle"], "wait_ms": 0});
                    let caller = agent.stopping_caller();
                    let outcome = agent.devices.call(&caller, ToolName::Check, arguments);
                    agent.finish_call(&request, outcome)?;
                }
                agent.change(|conversation| {
                    conversation.status = "Results retrieved. Send a prompt to continue.".into();
                    Ok(())
                })
            })();
            if let Err(error) = result {
                agent.report(format!(
                    "Could not retrieve results. No action was repeated. {error}"
                ));
            }
            agent.running.store(false, Ordering::SeqCst);
        });
        Ok(())
    }

    fn tool_requests(&self, matches: impl Fn(&ToolRequest) -> bool) -> Vec<ToolRequest> {
        let conversation = self.conversation.lock().unwrap();
        conversation
            .entry_list
            .iter()
            .filter_map(|entry| entry.request.clone())
            .filter(|request| !request.is_button_question() && matches(request))
            .collect()
    }

    fn run(
        self: &Arc<Self>,
        settings: crate::protocol::ModelSettings,
        respond: impl Fn(Value, &'static str, bool) -> io::Result<Value>,
    ) -> io::Result<()> {
        let mut next_search = None;
        let mut image_reply = None;
        loop {
            self.check_stopped()?;
            let mut target_list = Vec::new();
            for target in self.allowed_device_list() {
                let info = self.devices.info(&target.id);
                target_list.push(model_device(&target, info));
            }
            let mut request = {
                let conversation = self.conversation.lock().unwrap();
                model_request(
                    &settings,
                    &conversation.input_list,
                    &target_list,
                    &self.local,
                )
            };
            super::model_request::attach_captures(&mut request, &self.directory)?;
            let operation = if let Some(tool) = next_search.take() {
                super::search::enable(&mut request, tool);
                "search"
            } else {
                "chat"
            };
            let image_search = request["include"]
                .as_array()
                .is_some_and(|list| list.iter().any(|field| field == "web_search_call.results"));
            if let Some(results) = image_reply.take() {
                request["input"].as_array_mut().unwrap().push(json!({
                    "role": "developer",
                    "content": "Answer the user's request using the image results below as source data. Choose any pictures to display yourself. For an inline picture, copy its exact image_url into Markdown image syntax."
                }));
                request["input"].as_array_mut().unwrap().push(json!({
                    "role": "user", "content": format!("Image search results (JSON): {results}")
                }));
                request["tool_choice"] = json!("none");
            }
            let mut response = respond(request, operation, !image_search)?;
            self.check_stopped()?;
            let output_list = response["output"]
                .as_array_mut()
                .ok_or_else(|| io::Error::other("Model returned no output."))?;
            for item in output_list.iter_mut() {
                super::search::strip_sources(item);
            }
            if image_search
                && !output_list
                    .iter()
                    .any(|item| item["type"] == "function_call")
            {
                let images: Vec<_> = output_list
                    .iter()
                    .filter(|item| item["type"] == "web_search_call")
                    .filter_map(|item| item["results"].as_array())
                    .flatten()
                    .filter(|item| item["type"] == "image_result" && item["image_url"].is_string())
                    .map(|item| {
                        json!({"image_url": item["image_url"], "caption": item["caption"],
                                       "source_website_url": item["source_website_url"]})
                    })
                    .collect();
                if !images.is_empty() {
                    image_reply = Some(json!(images));
                    output_list.retain(|item| item["type"] != "message");
                }
            }
            self.change(|conversation| {
                conversation.input_list.extend(output_list.iter().cloned());
                for output in output_list.iter() {
                    if let Some(query) = super::search::query_for_call(output) {
                        conversation.entry_list.push(Entry::text("Search", query));
                    } else if output["type"] == "web_search_call" {
                        if let Some(entry) = conversation
                            .entry_list
                            .iter_mut()
                            .rev()
                            .find(|entry| entry.role == "Search")
                        {
                            super::search::append_images(entry, output);
                        }
                    } else if output["type"] == "message" {
                        let text = output["content"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(super::cited_text::cited_text)
                            .collect::<Vec<_>>()
                            .join("\n");
                        if !text.is_empty() {
                            conversation.entry_list.push(Entry::text("Agent", text));
                        }
                    }
                }
                self.response_preview.lock().unwrap().clear();
                Ok(())
            })?;
            let call_list: Vec<&Value> = output_list
                .iter()
                .filter(|output| output["type"] == "function_call")
                .collect();
            if image_reply.is_some() {
                continue;
            }
            if call_list.is_empty() {
                return self.change(|conversation| {
                    conversation.status = "Ready".into();
                    Ok(())
                });
            }
            let only_call = call_list.len() == 1;
            for call in call_list {
                match ToolName::from_value(&call["name"]) {
                    Some(ToolName::ShowButtons) => {
                        let mut waiting = false;
                        self.change(|conversation| {
                            waiting = conversation.show_buttons(call, only_call)?;
                            Ok(())
                        })?;
                        if waiting {
                            return Ok(());
                        }
                    }
                    Some(ToolName::Search) => next_search = self.prepare_search(call)?,
                    Some(ToolName::ShowDesktopPermissions) => {
                        self.show_desktop_permissions(call)?
                    }
                    _ => self.execute_call(call)?,
                }
            }
        }
    }

    fn finish_response(&self, result: io::Result<()>) {
        let Err(error) = result else { return };
        let stopped = self.stopped.load(Ordering::SeqCst);
        let message = error.to_string();

        if let Err(error) = self.change(|conversation| {
            let mut preview = self.response_preview.lock().unwrap();
            conversation.interrupt(&mut preview, stopped, message);
            Ok(())
        }) {
            eprintln!("Could not save interrupted response. {error}");
        }
    }

    fn request_response(
        &self,
        request: Value,
        operation: &'static str,
        preview: bool,
    ) -> io::Result<Value> {
        self.check_stopped()?;
        let request_id = uuid::Uuid::new_v4().to_string();
        let mut journal = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.directory.join("openai-events.jsonl"))?;
        let client = self.client.clone();
        let (sender, receiver) = mpsc::sync_channel(32);
        std::thread::spawn(move || {
            let result = client.respond_with_text(
                &request,
                |index, text| {
                    if !preview {
                        return Ok(());
                    }
                    sender
                        .send(ModelEvent::Text {
                            index,
                            text: text.into(),
                        })
                        .map_err(|_| io::Error::new(io::ErrorKind::Interrupted, "Stopped"))
                },
                |event| {
                    use std::io::Write;
                    let mut record = serde_json::to_vec(
                        &json!({"request_id":request_id,"operation":operation,"event":event}),
                    )?;
                    record.push(b'\n');
                    journal.write_all(&record)
                },
            );
            let _ = sender.send(ModelEvent::Completed(result));
        });
        loop {
            self.check_stopped()?;
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(ModelEvent::Completed(result)) => return result,
                Ok(ModelEvent::Text { index, text }) => {
                    self.response_preview.lock().unwrap().append(index, &text);
                    self.revision.fetch_add(1, Ordering::Relaxed);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => {
                    return Err(io::Error::other("Model request ended without a response."));
                }
            }
        }
    }

    fn prepare_search(&self, call: &Value) -> io::Result<Option<Value>> {
        let call_id = call["call_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing search call ID"))?;
        let arguments = call["arguments"].as_str().unwrap_or("");
        let (tool, output) = match super::search::hosted_tool(arguments) {
            Ok(tool) => (
                Some(tool),
                "Web search is configured for this conversation.".to_owned(),
            ),
            Err(error) => (None, error.to_string()),
        };
        self.change(|conversation| {
            conversation
                .input_list
                .push(json!({"type":"function_call_output","call_id":call_id,"output":output}));
            Ok(())
        })?;
        Ok(tool)
    }

    fn show_desktop_permissions(&self, call: &Value) -> io::Result<()> {
        let call_id = call["call_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing permission setup call ID"))?;
        let arguments = serde_json::from_str::<Value>(call["arguments"].as_str().unwrap_or(""))
            .unwrap_or(Value::Null);
        let target_list = self.allowed_device_list();
        let target = target_list
            .iter()
            .find(|target| Some(target.id.as_str()) == arguments["device_id"].as_str());

        self.change(|conversation| {
            let output = if let Some(target) = target {
                conversation
                    .entry_list
                    .push(Entry::text("Desktop permissions", target.id.clone()));
                format!(
                    "Offered Desktop Permissions on {}. The user can open it on that Mac.",
                    target.name
                )
            } else {
                "Choose an enabled Mac using its device ID.".to_owned()
            };
            conversation.input_list.push(json!({
                "type": "function_call_output", "call_id": call_id, "output": output,
            }));
            Ok(())
        })
    }

    fn execute_call(self: &Arc<Self>, call: &Value) -> io::Result<()> {
        self.check_stopped()?;
        let call_id = call["call_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing tool call ID"))?;
        let name = ToolName::from_value(&call["name"]).unwrap_or(ToolName::Conversations);
        let arguments = call["arguments"].as_str().unwrap_or_default();
        let arguments: Value = serde_json::from_str(arguments).unwrap_or_default();
        let device = arguments["device"].as_str();
        let device = device.or(arguments["destination"]["device"].as_str());
        let mut tool = arguments.clone();
        if tool.is_object() {
            tool["tool"] = json!(name);
        }
        let request = ToolRequest {
            id: uuid::Uuid::new_v4().to_string(),
            call_id: call_id.into(),
            host: device.unwrap_or_default().into(),
            tool,
            status: "running".into(),
            finished: false,
        };

        if matches!(name, ToolName::Check | ToolName::Cancel) {
            let outcome = self.devices.call(&self.caller(), name, arguments);
            // The entry that started the work shows its latest state.
            let handle = request.tool["handle"].as_str();
            for earlier in self.tool_requests(|earlier| {
                handle.is_some() && earlier.tool["handle"].as_str() == handle
            }) {
                self.update_tool_entry(&earlier.id, &outcome)?;
            }
            return self.answer_model(&request, outcome);
        }

        self.change(|conversation| {
            let mut entry = Entry::text("Tool", serde_json::to_string_pretty(&request.tool)?);
            entry.request = Some(request.clone());
            conversation.entry_list.push(entry);
            Ok(())
        })?;
        let outcome = self.devices.call(&self.caller(), name, arguments);
        self.finish_call(&request, outcome)
    }

    fn finish_call(&self, request: &ToolRequest, outcome: ToolOutcome) -> io::Result<()> {
        self.update_tool_entry(&request.id, &outcome)?;
        self.answer_model(request, outcome)
    }

    fn update_tool_entry(&self, id: &str, outcome: &ToolOutcome) -> io::Result<()> {
        let image = self.directory.join(format!("{id}.jpg"));
        if let Some(bytes) = &outcome.screenshot {
            std::fs::write(&image, bytes)?;
        }
        self.change(|conversation| {
            for entry in &mut conversation.entry_list {
                let Some(request) = &mut entry.request else {
                    continue;
                };
                if request.id != id {
                    continue;
                }
                request.status = outcome.reply.status.to_string();
                entry.text = tool_summary(&request.tool, outcome)?;
                if outcome.screenshot.is_some() {
                    entry.image = Some(image);
                }
                return Ok(());
            }
            Err(io::Error::other("Saved tool request is missing"))
        })
    }

    /// Gives the model the reply, even while the work continues. It can check again by handle.
    fn answer_model(&self, request: &ToolRequest, outcome: ToolOutcome) -> io::Result<()> {
        let id = &request.id;
        if let Some(bytes) = &outcome.screenshot {
            std::fs::write(self.directory.join(format!("{id}.jpg")), bytes)?;
        }
        self.change(|conversation| {
            conversation.input_list.push(json!({"type":"function_call_output",
                "call_id":request.call_id, "output":outcome.json().to_string()}));
            if outcome.screenshot.is_some() {
                conversation.input_list.push(json!({"role":"user", "content":[
                    {"type":"input_text", "text":format!("Screenshot for handle {}.", outcome.handle)},
                    {"type":"input_image", "capture_id":id, "detail":"high"}]}));
            }
            for entry in &mut conversation.entry_list {
                if let Some(saved) = &mut entry.request
                    && saved.id == *id
                {
                    saved.finished = true;
                }
            }
            Ok(())
        })
    }

    fn check_stopped(&self) -> io::Result<()> {
        if self.stopped.load(Ordering::SeqCst) {
            return Err(io::Error::other(
                "Stopped. No further model turns or tools will be submitted. Submitted actions cannot be undone.",
            ));
        }
        Ok(())
    }

    pub(super) fn change(
        &self,
        change: impl FnOnce(&mut Conversation) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut conversation = self.conversation.lock().unwrap();
        let mut updated = conversation.clone();
        change(&mut updated)?;
        updated.save(&self.directory)?;
        *conversation = updated;
        self.revision.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    pub(super) fn report(&self, message: String) {
        if let Err(error) = self.change(|conversation| {
            conversation.status = message;
            Ok(())
        }) {
            eprintln!("Could not save conversation. {error}");
        }
    }
}

enum ModelEvent {
    Text { index: usize, text: String },
    Completed(io::Result<Value>),
}

fn tool_summary(tool: &Value, outcome: &ToolOutcome) -> io::Result<String> {
    let output = &outcome.reply.output;
    let error = outcome.reply.error.as_deref().unwrap_or_default();
    if ToolName::from_value(&tool["tool"]) != Some(ToolName::Shell) {
        if output.is_null() {
            return Ok(error.into());
        }
        return Ok(serde_json::to_string_pretty(output)?);
    }
    let exit_status = match (outcome.reply.status, output["exit_code"].as_i64()) {
        (ToolStatus::Running, _) => "Still running".into(),
        (_, Some(code)) => format!("Exit {code}"),
        (_, None) => "Process ended without an exit code".into(),
    };
    Ok(format!(
        "{}\n\n{}\n{}{}{}",
        tool["command"].as_str().unwrap_or_default(),
        exit_status,
        output["stdout"].as_str().unwrap_or_default(),
        output["stderr"].as_str().unwrap_or_default(),
        error
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::TestWorkspace;

    #[test]
    fn empty_completed_response_and_interruptions_survive_reload() {
        use crate::client::chat::conversation_notice;

        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let workspace = TestWorkspace::new();
        let devices = workspace.tools.clone();

        for (case, notice, marker) in [
            ("complete", "", None),
            (
                "failed",
                "Model offline",
                Some("*Interrupted before replying.*"),
            ),
            ("stopped", "Stopped.", Some("*Stopped before replying.*")),
        ] {
            let id = uuid::Uuid::new_v4().to_string();
            store.create("mac", &id, case).unwrap();
            let path = store.conversation_dir(&id).unwrap();
            let agent = AgentLoop::load(
                client.clone(),
                devices.clone(),
                path.clone(),
                store.clone(),
                id,
            )
            .unwrap();
            agent
                .change(|conversation| {
                    conversation.entry_list.push(Entry::text("You", "Question"));
                    conversation.status = "Running".into();
                    Ok(())
                })
                .unwrap();
            agent.stopped.store(case == "stopped", Ordering::SeqCst);

            let result = agent.run(Default::default(), |_, _, _| {
                if case == "failed" {
                    return Err(io::Error::other("Model offline"));
                }
                Ok(json!({"status":"completed", "output":[]}))
            });
            agent.finish_response(result);

            let saved = Conversation::load(&path).unwrap();
            let visible = agent.view();
            assert_eq!(conversation_notice(&visible.status), notice);
            assert_eq!(saved.status, visible.status);
            let expected: Vec<_> = ["Question"].into_iter().chain(marker).collect();
            for entries in [&saved.entry_list, &visible.entry_list] {
                let text_list: Vec<_> = entries.iter().map(|entry| entry.text.as_str()).collect();
                assert_eq!(text_list, expected, "{case}");
            }
        }
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn a_saved_button_question_resumes_once_with_the_clicked_tool_output() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let workspace = TestWorkspace::new();
        let devices = workspace.tools.clone();
        let id = uuid::Uuid::new_v4().to_string();
        store.create("sender", &id, "Buttons").unwrap();
        let path = store.conversation_dir(&id).unwrap();
        let load = || {
            AgentLoop::load(
                client.clone(),
                devices.clone(),
                path.clone(),
                store.clone(),
                id.clone(),
            )
            .unwrap()
        };
        let agent = load();
        let call = json!({"type":"function_call","name":"show_buttons","call_id":"time",
            "arguments":json!({"question":"When?","buttons":["Morning","Afternoon"]}).to_string()});
        agent
            .run(Default::default(), |request, _, _| {
                assert!(request["input"].as_array().unwrap().is_empty());
                Ok(json!({"output":[call]}))
            })
            .unwrap();
        drop(agent);

        let agent = load();
        let view = agent.view();
        let question = view.entry_list[0].request.as_ref().unwrap();
        assert!(!question.finished);
        let sender = Target {
            id: "phone".into(),
            name: "Phone".into(),
        };
        assert!(
            agent
                .answer_with(&sender, &question.id, "Evening", |_| panic!(
                    "invalid selection resumed"
                ))
                .is_err()
        );

        let resumed = AtomicU64::new(0);
        std::thread::scope(|scope| {
            let agent = &agent;
            let sender = &sender;
            let resumed = &resumed;
            let call = &call;
            let answer_list = ["Morning", "Afternoon"].map(|label| {
                scope.spawn(move || agent.answer_with(sender, &question.id, label, |settings| {
                    resumed.fetch_add(1, Ordering::SeqCst);
                    agent.run(settings, |request, _, _| {
                        let inputs = request["input"].as_array().unwrap();
                        assert_eq!(inputs.len(), 2);
                        assert_eq!(&inputs[0], call);
                        assert_eq!(inputs[1]["type"], "function_call_output");
                        assert_eq!(inputs[1]["call_id"], "time");
                        let output: Value = serde_json::from_str(inputs[1]["output"].as_str().unwrap()).unwrap();
                        assert_eq!(output["answer"], label);
                        assert_eq!(output["sender"]["id"], "phone");
                        Ok(json!({"output":[{"type":"message","content":[{"text":"Got it."}]}]}))
                    }).unwrap();
                }))
            });
            let accepted = answer_list
                .into_iter()
                .map(|task| task.join().unwrap())
                .filter(Result::is_ok)
                .count();
            assert_eq!(accepted, 1);
        });
        assert_eq!(resumed.load(Ordering::SeqCst), 1);
        let saved = Conversation::load(&path).unwrap();
        assert_eq!(saved.entry_list[1].text, "Got it.");
        let answer = &saved.entry_list[0].text;
        agent
            .answer_with(&sender, &question.id, answer, |_| {
                panic!("duplicate selection resumed")
            })
            .unwrap();
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn refused_and_finished_commands_share_a_shape() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let workspace = TestWorkspace::new();
        let host = workspace.mac.id();
        let id = uuid::Uuid::new_v4().to_string();
        store.create("sender", &id, "Shell").unwrap();
        let path = store.conversation_dir(&id).unwrap();
        let devices = workspace.tools.clone();
        let agent =
            AgentLoop::load(client, devices, path.clone(), store.clone(), id.clone()).unwrap();
        let call = |call_id: &str| {
            let args = json!({"handle": uuid::Uuid::new_v4().to_string(), "device": host,
                "command": "echo partial; exit 7", "cwd": "/", "wait_ms": 20_000});
            json!({"name":"shell", "call_id":call_id, "arguments":args.to_string()})
        };
        agent.execute_call(&call("denied")).unwrap();
        store.set_allowed_targets(&id, vec![host.clone()]).unwrap();
        agent.execute_call(&call("ran")).unwrap();

        let history = Conversation::load(&path).unwrap();
        let outputs: Vec<Value> = history
            .input_list
            .iter()
            .map(|item| serde_json::from_str(item["output"].as_str().unwrap()).unwrap())
            .collect();
        let [denied, ran] = outputs.as_slice() else {
            panic!("expected two shell outputs")
        };
        let fields = |reply: &Value| {
            reply
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(fields(denied), fields(ran));
        assert_eq!(denied["status"], "failed");
        assert!(denied["output"].is_null());
        assert!(
            denied["error"]
                .as_str()
                .unwrap()
                .contains("that you can use")
        );
        assert_eq!(ran["status"], "completed");
        assert_eq!(ran["output"]["exit_code"], 7);
        assert_eq!(ran["output"]["stdout"], "partial\n");
        assert!(history.entry_list[1].text.contains("Exit 7\npartial"));

        // A check that names no call leaves every other entry alone.
        let broken = |name: &str, arguments: &str| json!({"name":name, "call_id":name, "arguments":arguments});
        agent
            .execute_call(&broken("shell", "{\"extra\":1}"))
            .unwrap();
        agent.execute_call(&broken("check", "{}")).unwrap();
        let history = Conversation::load(&path).unwrap();
        assert!(history.entry_list[2].text.contains("unknown field `extra`"));
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn stopping_a_task_cancels_commands_left_running_and_starts_no_more() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let workspace = TestWorkspace::new();
        let host = workspace.mac.id();
        let id = uuid::Uuid::new_v4().to_string();
        store.create("sender", &id, "Shell").unwrap();
        store.set_allowed_targets(&id, vec![host.clone()]).unwrap();
        let path = store.conversation_dir(&id).unwrap();
        let devices = workspace.tools.clone();
        let agent = AgentLoop::load(client, devices, path, store, id).unwrap();
        let shell = |command: &str| {
            let args = json!({"handle": uuid::Uuid::new_v4().to_string(), "device": host,
                "command": command, "cwd": workspace.directory.0, "wait_ms": 0});
            json!({"name":"shell", "call_id":command, "arguments":args.to_string()})
        };
        agent.execute_call(&shell("sleep 30")).unwrap();
        let status = || agent.view().entry_list[0].request.clone().unwrap().status;
        assert_eq!(status(), "running");

        agent.stop();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while status() == "running" {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(status(), "cancelled");
        assert!(agent.execute_call(&shell("printf x >> runs")).is_err());
        assert!(!workspace.directory.0.join("runs").exists());
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn model_copy_saves_the_receipt_and_denied_attempt_to_chat_history() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let workspace = TestWorkspace::new();
        let devices = workspace.tools.clone();
        let host = workspace.mac.id();
        let id = uuid::Uuid::new_v4().to_string();
        store.create("sender", &id, "Transfer").unwrap();
        let path = store.conversation_dir(&id).unwrap();
        let agent =
            AgentLoop::load(client, devices, path.clone(), store.clone(), id.clone()).unwrap();
        let source = directory.join("from");
        let destination = directory.join("to");
        std::fs::write(&source, b"abc").unwrap();

        for (index, allowed) in [false, true].into_iter().enumerate() {
            if allowed {
                store.set_allowed_targets(&id, vec![host.clone()]).unwrap();
            }
            let call_id = index.to_string();
            let args = json!({"handle": uuid::Uuid::new_v4().to_string(), "source":{"device":host,"path":source},
                "destination":{"device":host,"path":destination}, "overwrite":false, "wait_ms":20_000});
            agent.run(Default::default(), |request, _, _| {
                let input = request["input"].as_array().unwrap();
                let replied = input.iter().any(|item| item["type"] == "function_call_output" && item["call_id"] == call_id);
                if replied { return Ok(json!({"output":[]})); }
                Ok(json!({"output":[{"type":"function_call","name":"copy","call_id":call_id,"arguments":args.to_string()}]}))
            }).unwrap();
            assert_eq!(destination.exists(), allowed);
        }

        let history = Conversation::load(&path).unwrap();
        assert_eq!(history.entry_list.len(), 2);
        assert!(history.entry_list[0].text.contains("that you can use"));
        assert_eq!(
            history.entry_list[1].request.as_ref().unwrap().status,
            "completed"
        );
        assert!(
            history.entry_list[1]
                .text
                .contains("ba7816bf8f01cfea414140de5dae2223")
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn permission_setup_is_offered_only_on_the_enabled_host() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let workspace = TestWorkspace::new();
        let devices = workspace.tools.clone();
        let host = workspace.mac.id();
        let id = uuid::Uuid::new_v4().to_string();
        store.create("sender", &id, "Setup").unwrap();
        store.set_allowed_targets(&id, vec![host.clone()]).unwrap();
        let path = store.conversation_dir(&id).unwrap();
        let agent = AgentLoop::load(client, devices, path.clone(), store, id).unwrap();

        agent.run(Default::default(), |request, _, _| {
            if request["input"].as_array().unwrap().is_empty() {
                let calls: Vec<_> = ["missing", host.as_str()].iter().enumerate().map(|(index, target)| {
                    json!({"type":"function_call", "call_id": index.to_string(),
                           "name":"show_desktop_permissions", "arguments":json!({"device_id":target}).to_string()})
                }).collect();
                return Ok(json!({"output": calls}));
            }
            let inputs = request["input"].as_array().unwrap();
            assert_eq!(inputs[2]["call_id"], "0");
            assert!(inputs[2]["output"].as_str().unwrap().contains("Choose an enabled Mac"));
            assert_eq!(inputs[3]["call_id"], "1");
            assert!(inputs[3]["output"].as_str().unwrap().contains("Offered Desktop Permissions"));
            Ok(json!({"output":[]}))
        }).unwrap();

        let saved = Conversation::load(&path).unwrap();
        assert_eq!(saved.entry_list.len(), 1);
        assert_eq!(saved.entry_list[0].role, "Desktop permissions");
        assert_eq!(saved.entry_list[0].text, host);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
