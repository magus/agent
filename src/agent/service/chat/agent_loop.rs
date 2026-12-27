use super::conversation::Conversation;
use super::model_request::{model_device, model_request};
use super::response_preview::ResponsePreview;
use crate::devices::ToolConnection;
use crate::protocol::Target;
use crate::protocol::ToolName;
use crate::protocol::{ConversationView, Entry, ToolRequest};
use crate::service::ServiceStore;
use crate::service::chatgpt::ChatGptClient;
use base64::Engine;
use serde_json::{Value, json};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

pub(crate) struct AgentLoop {
    pub client: Arc<ChatGptClient>,
    pub devices: Arc<ToolConnection>,
    pub(super) conversation: Mutex<Conversation>,
    pub(super) directory: PathBuf,
    pub(super) running: AtomicBool,
    pub(super) stopped: AtomicBool,
    submission: Mutex<()>,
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
        devices: Arc<ToolConnection>,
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
            submission: Mutex::new(()),
            revision: AtomicU64::new(0),
            run_id: AtomicU64::new(0),
            response_preview: Mutex::new(ResponsePreview::default()),
        });
        Ok(agent)
    }

    pub fn allowed_target_list(&self) -> io::Result<Vec<Target>> {
        let record = self.policy.get(&self.id)?;
        Ok(self
            .devices
            .target_list()
            .into_iter()
            .filter(|target| record.allowed_target_list.contains(&target.id))
            .collect())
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

    fn respond_to_prompt(&self, mut settings: crate::protocol::ModelSettings) -> io::Result<()> {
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
        let run_id = self.run_id.load(Ordering::SeqCst);
        let request_list: Vec<ToolRequest> = self
            .conversation
            .lock()
            .unwrap()
            .entry_list
            .iter()
            .filter_map(|entry| entry.request.clone())
            .filter(|request| {
                !request.finished
                    && request.tool["tool"] != ToolName::Copy.as_str()
                    && !request.is_button_question()
            })
            .collect();
        let agent = self.clone();
        std::thread::spawn(move || {
            let _submission = agent.submission.lock().unwrap();
            for request in request_list {
                let message = match agent.devices.cancel(&request.host, &request.id) {
                    Ok(_) => "Stop requested. Submitted actions may already have acted; retrieve their results.".into(),
                    Err(error) => format!("Stopped. Cancellation could not be confirmed. {error}"),
                };
                if agent.run_id.load(Ordering::SeqCst) == run_id {
                    agent.report(message);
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
            let request_list: Vec<ToolRequest> = agent
                .conversation
                .lock()
                .unwrap()
                .entry_list
                .iter()
                .filter_map(|entry| entry.request.clone())
                .filter(|request| {
                    !request.finished
                        && request.tool["tool"] != ToolName::Copy.as_str()
                        && !request.is_button_question()
                })
                .collect();
            let result = (|| {
                for request in request_list {
                    let job = match agent.policy.with_target_access(
                        &agent.id,
                        &request.host,
                        || {
                            agent
                                .devices
                                .status_for(&request.host, &request.id, &request.owner)
                        },
                    ) {
                        Ok(job) => job,
                        Err(error) if error.to_string() == "Request not found" => {
                            json!({"status":"not_found", "result":{"error":"No saved result is accessible to this device. No action was repeated."}})
                        }
                        Err(error) => return Err(error),
                    };
                    agent.record_result(&request.id, &request.host, job)?;
                }
                agent.change(|conversation| {
                    conversation.status = if conversation.pending() {
                        "A tool is still running. Retrieve again to check."
                    } else {
                        "Results retrieved. Send a prompt to continue."
                    }
                    .into();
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

    fn run(
        &self,
        settings: crate::protocol::ModelSettings,
        respond: impl Fn(Value, &'static str, bool) -> io::Result<Value>,
    ) -> io::Result<()> {
        let mut next_search = None;
        let mut image_reply = None;
        loop {
            self.check_stopped()?;
            let mut target_list = Vec::new();
            for target in self.allowed_target_list()? {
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
                    Some(ToolName::Copy) => self.copy_files(call)?,
                    Some(ToolName::ShowDesktopPermissions) => {
                        self.show_desktop_permissions(call)?
                    }
                    Some(ToolName::Shell | ToolName::Computer | ToolName::Conversations) | None => {
                        self.execute_call(call)?
                    }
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

    fn copy_files(&self, call: &Value) -> io::Result<()> {
        let call_id = call["call_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing copy call ID"))?;
        let arguments: Value =
            serde_json::from_str(call["arguments"].as_str().unwrap_or("")).unwrap_or(Value::Null);
        let id = uuid::Uuid::new_v4().to_string();
        let mut entry = Entry::text("Tool", "");
        entry.request = Some(ToolRequest {
            id: id.clone(),
            call_id: call_id.into(),
            owner: self.local.id.clone(),
            host: arguments["destination"]["device"]
                .as_str()
                .unwrap_or("local")
                .to_owned(),
            tool: json!({"tool":ToolName::Copy, "source":arguments["source"], "destination":arguments["destination"], "overwrite":arguments["overwrite"]}),
            status: "running".into(),
            finished: false,
        });
        self.change(|conversation| {
            conversation.entry_list.push(entry);
            Ok(())
        })?;

        let result = (|| {
            let copy: crate::devices::CopyRequest = serde_json::from_value(arguments)?;
            self.devices.copy_files(&copy, || {
                self.check_stopped()?;
                for endpoint in [&copy.source, &copy.destination] {
                    let local = endpoint.device == "local" || endpoint.device == self.local.id;
                    if local && self.devices.has_confined_local_files() {
                        continue;
                    }
                    let host = if local {
                        &self.local.id
                    } else {
                        &endpoint.device
                    };
                    self.policy.with_target_access(&self.id, host, || Ok(()))?;
                }
                Ok(())
            })
        })();
        let job = match result {
            Ok(receipt) => json!({"status":"completed","result":receipt}),
            Err(error) => json!({"status":"failed","result":{"error":error.to_string()}}),
        };
        self.record_result(&id, &self.local.id, job)
    }

    fn show_desktop_permissions(&self, call: &Value) -> io::Result<()> {
        let call_id = call["call_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing permission setup call ID"))?;
        let arguments = serde_json::from_str::<Value>(call["arguments"].as_str().unwrap_or(""))
            .unwrap_or(Value::Null);
        let target_list = self.allowed_target_list()?;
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

    fn execute_call(&self, call: &Value) -> io::Result<()> {
        self.check_stopped()?;
        let call_id = call["call_id"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing tool call ID"))?;
        let parsed = parse_call(call).and_then(|(host, tool)| {
            self.policy
                .with_target_access(&self.id, &host, || self.devices.validate(&host, &tool))?;
            Ok((host, tool))
        });
        let (host, tool) = match parsed {
            Ok(parsed) => parsed,
            Err(error) => {
                return self.change(|conversation| {
                    let status = if error.kind() == io::ErrorKind::PermissionDenied {
                        "denied"
                    } else {
                        "failed"
                    };
                    let output =
                        super::shell_output::unsubmitted_output(call, status, &error.to_string());
                    conversation.input_list.push(
                        json!({"type":"function_call_output", "call_id":call_id, "output":output}),
                    );
                    conversation
                        .entry_list
                        .push(Entry::text("Tool error", error.to_string()));
                    Ok(())
                });
            }
        };
        let id = uuid::Uuid::new_v4().to_string();
        let request = ToolRequest {
            owner: self.local.id.clone(),
            id: id.clone(),
            call_id: call_id.into(),
            host: host.clone(),
            tool: tool.clone(),
            status: "Submitting".into(),
            finished: false,
        };
        self.change(|conversation| {
            conversation.entry_list.push(Entry {
                sender: None,
                message_id: None,
                role: "Tool".into(),
                text: serde_json::to_string_pretty(&tool)?,
                image: None,
                request: Some(request),
                image_result_list: Vec::new(),
            });
            Ok(())
        })?;
        let result = {
            let _submission = self.submission.lock().unwrap();
            self.check_stopped()?;
            self.policy
                .with_target_access(&self.id, &host, || self.devices.submit(&host, &id, tool))
        };
        let job = match result {
            Ok(job) => job,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                json!({"status":"denied", "result":{"error":error.to_string(), "dispatched":false}})
            }
            Err(error) => {
                return Err(io::Error::other(format!(
                    "Connection failed during submission. Retrieve request {id} before continuing. {error}"
                )));
            }
        };
        let job = crate::devices::wait_for_job(
            job,
            |job| {
                self.record_result(&id, &host, job)?;
                self.check_stopped()
            },
            || {
                self.check_stopped()?;
                self.policy.with_target_access(&self.id, &host, || self.devices.status(&host, &id)).map_err(|error| {
                io::Error::other(format!("Connection interrupted. Retrieve request {id}; do not submit it again. {error}"))
            })
            },
        )?;
        self.record_result(&id, &host, job)
    }

    fn record_result(&self, id: &str, host: &str, mut job: Value) -> io::Result<()> {
        let finished = job["status"] != "running";
        let capture = &job["result"]["result"]["capture"];
        let image = if job["tool"]["tool"] == "computer" && !capture["file"].is_null() {
            self.change(|conversation| {
                let entry = conversation
                    .entry_list
                    .iter_mut()
                    .find(|entry| {
                        entry
                            .request
                            .as_ref()
                            .is_some_and(|request| request.id == id)
                    })
                    .ok_or_else(|| io::Error::other("Saved tool request is missing"))?;
                entry.text = serde_json::to_string_pretty(&job)?;
                entry.request.as_mut().unwrap().status = "Downloading screenshot".into();
                Ok(())
            })?;
            let bytes = self
                .devices
                .read_capture(host, &capture["file"], || {
                    self.policy.with_target_access(&self.id, host, || Ok(()))
                })
                .map_err(|error| {
                    io::Error::other(format!(
                        "Capture {id} finished. Retrieve its saved screenshot: {error}"
                    ))
                })?;
            let path = self.directory.join(format!("{id}.jpg"));
            std::fs::write(&path, bytes)?;
            Some(path)
        } else if let Some(encoded) = job["result"]
            .as_object_mut()
            .and_then(|result| result.remove("image_base64"))
        {
            // Existing device jobs can still carry their original inline screenshot.
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(encoded.as_str().unwrap_or(""))
                .map_err(io::Error::other)?;
            let path = self.directory.join(format!("{id}.jpg"));
            std::fs::write(&path, bytes)?;
            Some(path)
        } else {
            None
        };
        let has_image = image.is_some();
        self.change(|conversation| {
            let entry = conversation.entry_list.iter_mut().find(|entry| entry.request.as_ref().is_some_and(|request| request.id == id))
                .ok_or_else(|| io::Error::other("Saved tool request is missing"))?;
            let request = entry.request.as_mut().unwrap();
            if request.finished { return Ok(()); }
            request.status = job["status"].as_str().unwrap_or("unknown").into();
            if !finished { return Ok(()); }
            request.finished = true;
            entry.image = image;
            entry.text = if request.tool["tool"] == ToolName::Computer.as_str() {
                serde_json::to_string_pretty(&job)?
            } else {
                tool_summary(&request.tool, &job["result"])?
            };
            let text = if request.tool["tool"] == ToolName::Shell.as_str() {
                if !job["result"].is_object() {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "Expected a shell result object"));
                }
                let fields = job.as_object_mut().unwrap();
                fields.entry("id").or_insert_with(|| json!(request.id));
                fields.entry("owner").or_insert_with(|| json!(request.owner));
                fields.entry("tool").or_insert_with(|| request.tool.clone());
                super::shell_output::shell_output(job)
            } else {
                serde_json::to_string(&job)?
            };
            conversation.input_list.push(json!({"type":"function_call_output", "call_id":request.call_id, "output":text}));
            if has_image {
                conversation.input_list.push(json!({"role":"user", "content":[
                    {"type":"input_text", "text":format!("Screenshot returned by tool request {id}. Inspect it before choosing another action.")},
                    {"type":"input_image", "capture_id":id, "detail":"high"}]}));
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

fn parse_call(call: &Value) -> io::Result<(String, Value)> {
    let arguments: Value = serde_json::from_str(call["arguments"].as_str().unwrap_or(""))?;
    let host = arguments["device_id"]
        .as_str()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| io::Error::other("Specify an enabled device_id."))?
        .to_owned();
    let tool = match ToolName::from_value(&call["name"]) {
        Some(ToolName::Shell) => {
            json!({"tool":ToolName::Shell, "command":arguments["command"], "cwd":arguments["cwd"], "timeout_seconds":arguments["timeout_seconds"]})
        }
        Some(ToolName::Computer) => {
            let action: Value =
                serde_json::from_str(arguments["action_json"].as_str().unwrap_or(""))?;
            let operation = action["operation"].as_str().unwrap_or("");
            if ![
                "capture",
                "windows",
                "show_dock",
                "click",
                "keys",
                "paste",
                "drag",
            ]
            .contains(&operation)
            {
                return Err(io::Error::other("Unsupported computer action"));
            }
            json!({"tool":ToolName::Computer, "action":action})
        }
        _ => {
            return Err(io::Error::other(
                "Unknown tool. Only shell and computer are available.",
            ));
        }
    };
    Ok((host, tool))
}

fn tool_summary(tool: &Value, result: &Value) -> io::Result<String> {
    if tool["tool"] == ToolName::Copy.as_str() {
        return Ok(serde_json::to_string_pretty(result)?);
    }
    if tool["tool"] == ToolName::Shell.as_str() {
        let exit_status = match result["exit_code"].as_i64() {
            Some(code) => format!("Exit {code}"),
            None => "Process ended without an exit code".into(),
        };
        return Ok(format!(
            "{}\n\n{}\n{}{}{}",
            tool["command"].as_str().unwrap_or(""),
            exit_status,
            result["stdout"].as_str().unwrap_or(""),
            result["stderr"].as_str().unwrap_or(""),
            result["error"].as_str().unwrap_or("")
        ));
    }
    let action = serde_json::to_string(&tool["action"])?;
    if result["ok"] == false || result.get("error").is_some() {
        return Ok(format!("{action}\n{}", serde_json::to_string(result)?));
    }
    Ok(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_completed_response_and_interruptions_survive_reload() {
        use crate::client::chat::conversation_notice;

        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let devices = ToolConnection::new(crate::devices::device_with_kind("service", false));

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
        let devices = ToolConnection::new(crate::devices::device_with_kind("service", false));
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
    fn shell_validation_and_process_results_share_a_shape() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let devices = ToolConnection::new(crate::devices::device_with_kind("Mac", true));
        let host = devices.local_device().id;
        let id = uuid::Uuid::new_v4().to_string();
        store.create("sender", &id, "Shell").unwrap();
        let path = store.conversation_dir(&id).unwrap();
        let agent =
            AgentLoop::load(client, devices, path.clone(), store.clone(), id.clone()).unwrap();
        let args = json!({"device_id": host, "command": "echo partial; exit 7", "cwd": "/", "timeout_seconds": 10});
        let call = json!({"name":"shell", "call_id":"denied", "arguments":args.to_string()});
        agent.execute_call(&call).unwrap();

        store.set_allowed_targets(&id, vec![host]).unwrap();
        let call = json!({"name":"shell", "call_id":"ran", "arguments":args.to_string()});
        agent.execute_call(&call).unwrap();

        let history = Conversation::load(&path).unwrap();
        let outputs: Vec<Value> = history
            .input_list
            .iter()
            .map(|item| serde_json::from_str(item["output"].as_str().unwrap()).unwrap())
            .collect();
        let [denied, ran] = outputs.as_slice() else {
            panic!("expected two shell outputs")
        };
        assert!(
            denied
                .as_object()
                .unwrap()
                .keys()
                .eq(ran.as_object().unwrap().keys())
        );
        assert!(
            denied["result"]
                .as_object()
                .unwrap()
                .keys()
                .eq(ran["result"].as_object().unwrap().keys())
        );
        assert_eq!(denied["status"], "denied");
        assert_eq!(denied["result"]["dispatched"], false);
        assert!(
            denied["result"]["error"]
                .as_str()
                .unwrap()
                .contains("not enabled")
        );
        assert!(denied["result"]["stdout"].is_null());
        assert_eq!(ran["status"], "failed");
        assert_eq!(ran["result"]["dispatched"], true);
        assert_eq!(ran["result"]["exit_code"], 7);
        assert_eq!(ran["result"]["stdout"], "partial\n");
        assert_eq!(ran["result"]["timed_out"], false);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn model_copy_saves_the_receipt_and_denied_attempt_to_chat_history() {
        let directory = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let store = Arc::new(ServiceStore::load(directory.clone()).unwrap());
        let client = Arc::new(ChatGptClient::new("test", "urn:uuid:test".into()));
        let devices = ToolConnection::new(crate::devices::device_with_kind("Mac", true));
        let host = devices.local_device().id;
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
            let args = json!({"source":{"device":host,"path":source}, "destination":{"device":host,"path":destination}, "overwrite":false});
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
        assert!(history.entry_list[0].text.contains("not enabled"));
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
        let devices = ToolConnection::new(crate::devices::device_with_kind("Mac", true));
        let host = devices.local_device().id;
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

    #[test]
    fn tool_calls_require_a_device_id_and_cannot_request_pairing() {
        assert!(parse_call(&json!({"name":"shell", "arguments":"{}"})).is_err());
        let arguments =
            json!({"device_id":"mini", "action_json":"{\"operation\":\"approve\"}"}).to_string();
        assert!(parse_call(&json!({"name":"computer", "arguments":arguments})).is_err());
        assert!(
            parse_call(&json!({"name":"approve", "arguments":"{\"device_id\":\"mini\"}"})).is_err()
        );
        let arguments =
            json!({"device_id":"mini", "action_json":"{\"operation\":\"capture\"}"}).to_string();
        let (host, tool) = parse_call(&json!({"name":"computer", "arguments":arguments})).unwrap();
        assert_eq!(host, "mini");
        assert_eq!(tool["action"]["operation"], "capture");

        let arguments = json!({"device_id":"mini", "action_json":r#"{"operation":"show_dock"}"#});
        let call = json!({"name":"computer", "arguments":arguments.to_string()});
        let (_, tool) = parse_call(&call).unwrap();
        assert_eq!(tool["action"]["operation"], "show_dock");
    }
}
