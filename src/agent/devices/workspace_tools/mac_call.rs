use super::tool_caller::ToolCaller;
use super::tool_outcome::ToolOutcome;
use super::workspace_tools::WorkspaceTools;
use crate::devices::tool_call::ToolReply;
use crate::devices::tool_store::Tool;
use crate::devices::workspace_link::{LinkAnswer, LinkRequest, PendingAnswer, ServiceLink};
use serde_json::{Value, json};
use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Extra time for a request and its answer to cross the network.
const REPLY_TIME: Duration = Duration::from_secs(5);

const OFFLINE: &str = "This Mac is offline, so nothing ran. Open Agent on it, then try again.";
const LOST: &str = "The connection to the Mac was lost. The work may still be running. \
                    Call check with this handle.";
const NEVER_ARRIVED: &str = "Nothing ran. The connection was lost before the call reached the Mac. \
                             The same handle can be used again.";

impl WorkspaceTools {
    /// What a connected Mac can do now.
    pub fn info(&self, device: &str) -> io::Result<Value> {
        let link = self
            .service
            .links
            .wait_for(device, Duration::ZERO)
            .ok_or_else(|| io::Error::other("This Mac is offline."))?;
        let answer = link.send(&LinkRequest::Info, &[])?.wait(REPLY_TIME)?;
        Ok(answer.result)
    }

    pub(super) fn start_on_mac(
        self: &Arc<Self>,
        caller: &ToolCaller,
        id: &str,
        device: &str,
        tool: Tool,
        wait: Duration,
    ) -> io::Result<ToolOutcome> {
        tool.validate()?;
        let request = json!({"device": device, "tool": tool});
        let started = {
            let _starting = self.starting.lock().unwrap();
            let link = self.service.links.wait_for(device, Duration::ZERO);
            // Nothing is saved for an offline Mac, so the same handle works once it is back.
            if link.is_none() && self.calls.saved(id)?.is_none() {
                return Ok(ToolReply::failed(OFFLINE).into());
            }
            let earlier = self.calls.record(id, &request)?;
            let finished = earlier.is_some_and(|reply| reply.finished());
            // Start is sent here or never. A call the Mac does not have will not run later.
            link.filter(|_| !finished).map(|link| {
                let start = LinkRequest::Start {
                    call: id.into(),
                    tool,
                    wait_ms: wait.as_millis() as u64,
                };
                self.ask(caller, device, &link, &start)
            })
        };
        self.follow(caller, id, wait, started, |wait_ms| LinkRequest::Check {
            call: id.into(),
            wait_ms,
        })
    }

    fn ask(
        &self,
        caller: &ToolCaller,
        device: &str,
        link: &Arc<ServiceLink>,
        request: &LinkRequest,
    ) -> io::Result<PendingAnswer> {
        let mut answer = None;
        self.send(caller, device, &mut || {
            answer = Some(link.send(request, &[]));
            Ok(())
        })?;
        answer.ok_or_else(|| io::Error::other("The request was not sent."))?
    }

    /// Waits for a saved call to end or the time to be up. After a lost connection, it asks the Mac
    /// how the call is going and never starts it again.
    pub(super) fn follow(
        &self,
        caller: &ToolCaller,
        id: &str,
        wait: Duration,
        mut asked: Option<io::Result<PendingAnswer>>,
        ask: impl Fn(u64) -> LinkRequest,
    ) -> io::Result<ToolOutcome> {
        // Once a call can be seen here, its start has been sent, so the Mac gets that first.
        let saved = {
            let _starting = self.starting.lock().unwrap();
            self.calls.saved(id)?
        };
        let saved = saved.ok_or_else(|| {
            io::Error::other("You have no call with this handle. Nothing was started for it.")
        })?;
        if saved.is_expired() {
            return Ok(saved.reply.into());
        }
        let Some(device) = saved.request["device"].as_str() else {
            return self.wait_for_copy(caller, id, &saved.request, wait);
        };
        if saved.reply.finished() {
            self.send(caller, device, &mut || Ok(()))?;
            return Ok(ToolOutcome {
                screenshot: self.calls.saved_screenshot(id)?,
                ..saved.reply.into()
            });
        }

        let deadline = Instant::now() + wait;
        loop {
            let time_left = || deadline.saturating_duration_since(Instant::now());
            let answer = match asked.take() {
                Some(answer) => answer,
                None => {
                    // A Mac that just dropped gets the rest of the time to come back.
                    let Some(link) = self.service.links.wait_for(device, time_left()) else {
                        return Ok(lost());
                    };
                    let request = ask(time_left().as_millis() as u64);
                    self.ask(caller, device, &link, &request)
                }
            };
            match answer.and_then(|answer| answer.wait(time_left() + REPLY_TIME)) {
                Ok(answer) => return self.finish_on_mac(id, &saved.request, answer),
                Err(error) if error.kind() == io::ErrorKind::ConnectionAborted => {}
                Err(error) if error.kind() == io::ErrorKind::TimedOut => return Ok(lost()),
                Err(error) => return Err(error),
            }
        }
    }

    fn finish_on_mac(
        &self,
        id: &str,
        request: &Value,
        answer: LinkAnswer,
    ) -> io::Result<ToolOutcome> {
        let Some(reply) = serde_json::from_value::<Option<ToolReply>>(answer.result)? else {
            // Not saved as failed, so the caller can send the same call again.
            return Ok(ToolReply::failed(NEVER_ARRIVED).into());
        };
        let screenshot = (!answer.bytes.is_empty()).then_some(answer.bytes);
        if reply.finished() {
            if let Some(image) = &screenshot {
                self.calls.save_screenshot(id, image)?;
            }
            self.calls.finish(id, request, &reply);
        }
        Ok(ToolOutcome {
            screenshot,
            ..reply.into()
        })
    }
}

fn lost() -> ToolOutcome {
    ToolReply {
        error: Some(LOST.into()),
        ..ToolReply::running()
    }
    .into()
}
