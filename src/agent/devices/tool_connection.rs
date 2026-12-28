use super::device_service::{DeviceService, RemoteRequest};
use crate::protocol::Endpoint;
use crate::protocol::Target;
use serde_json::Value;
use std::io;
use std::sync::Arc;

/// How a client reaches the services paired with this device.
pub(crate) struct ToolConnection {
    service: Arc<DeviceService>,
}

impl ToolConnection {
    pub(crate) fn new(service: Arc<DeviceService>) -> Arc<Self> {
        Arc::new(Self { service })
    }

    pub(crate) fn service_request(
        &self,
        configured: &Endpoint,
        host: &str,
        request: Value,
    ) -> io::Result<Value> {
        if configured.id() == host {
            return self.service.configured_workspace_call(configured, request);
        }

        self.service.call(host, RemoteRequest::Service { request })
    }

    pub(crate) fn local_device(&self) -> Target {
        self.service.local_target()
    }

    pub(crate) fn target_list(&self) -> Vec<Target> {
        self.service.target_list()
    }

    pub(crate) fn info(&self, host: &str) -> io::Result<Value> {
        self.service.call(host, RemoteRequest::Info)
    }
}
