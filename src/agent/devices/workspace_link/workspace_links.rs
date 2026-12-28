use super::service_link::ServiceLink;
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// The Macs connected to the service now.
#[derive(Default)]
pub(in crate::devices) struct WorkspaceLinks {
    link_by_device: Mutex<HashMap<String, Arc<ServiceLink>>>,
    connected: Condvar,
}

impl WorkspaceLinks {
    /// A Mac reconnects before the service notices that its old connection died, so the newest wins.
    pub fn add(&self, device: &str, link: Arc<ServiceLink>) {
        let replaced = self
            .link_by_device
            .lock()
            .unwrap()
            .insert(device.into(), link);
        if let Some(old) = replaced {
            old.close();
        }
        self.connected.notify_all();
    }

    pub fn remove(&self, device: &str, link: &Arc<ServiceLink>) {
        link.close();
        let mut link_by_device = self.link_by_device.lock().unwrap();
        if link_by_device
            .get(device)
            .is_some_and(|current| Arc::ptr_eq(current, link))
        {
            link_by_device.remove(device);
        }
    }

    /// Returns the connection, or waits for the Mac to come back.
    pub fn wait_for(&self, device: &str, wait: Duration) -> Option<Arc<ServiceLink>> {
        let open_link = |links: &HashMap<String, Arc<ServiceLink>>| {
            links.get(device).filter(|link| link.is_open()).cloned()
        };
        let links = self.link_by_device.lock().unwrap();
        let (links, _) = self
            .connected
            .wait_timeout_while(links, wait, |links| open_link(links).is_none())
            .unwrap();
        open_link(&links)
    }

    pub fn is_connected(&self, device: &str) -> bool {
        self.wait_for(device, Duration::ZERO).is_some()
    }

    /// Closes the connections of Macs that no longer have Tool access anywhere.
    pub fn retain(&self, has_tool_access: impl Fn(&str) -> bool) {
        self.link_by_device.lock().unwrap().retain(|device, link| {
            let keep = has_tool_access(device);
            if !keep {
                link.close();
            }
            keep
        });
    }
}
