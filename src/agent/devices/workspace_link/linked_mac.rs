use super::mac_link::serve_link;
use super::workspace_links::WorkspaceLinks;
use crate::devices::device_service::DeviceService;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// A test Mac that stays connected to a service, like the installed app.
pub(crate) struct LinkedMac {
    pub mac: Arc<DeviceService>,
    service: Arc<DeviceService>,
    pub online: Arc<AtomicBool>,
}

impl LinkedMac {
    pub fn new(mac: Arc<DeviceService>, service: Arc<DeviceService>) -> Self {
        let online = Arc::new(AtomicBool::new(true));
        let linked = Self {
            mac: mac.clone(),
            service: service.clone(),
            online: online.clone(),
        };
        let endpoint = service.workspace_device().unwrap();
        let service = Arc::downgrade(&service);
        thread::spawn(move || {
            while service.strong_count() > 0 {
                if online.load(Ordering::SeqCst) {
                    let tools = mac.tools.as_ref().unwrap();
                    let _ = serve_link(&endpoint, &mac.identity, tools);
                }
                thread::sleep(Duration::from_millis(20));
            }
        });
        linked.wait_until(true);
        linked
    }

    pub fn id(&self) -> String {
        self.mac.local_target().id
    }

    /// The Mac connects again right away.
    pub fn drop_connection(&self) {
        let link = self.links().wait_for(&self.id(), Duration::ZERO);
        link.unwrap().close();
    }

    pub fn go_offline(&self) {
        self.online.store(false, Ordering::SeqCst);
        if let Some(link) = self.links().wait_for(&self.id(), Duration::ZERO) {
            link.close();
        }
        self.wait_until(false);
    }

    pub fn come_back(&self) {
        self.online.store(true, Ordering::SeqCst);
        self.wait_until(true);
    }

    pub fn is_connected(&self) -> bool {
        self.links().is_connected(&self.id())
    }

    pub fn wait_until(&self, connected: bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.is_connected() != connected {
            assert!(Instant::now() < deadline, "connected should be {connected}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn links(&self) -> &WorkspaceLinks {
        &self.service.links
    }
}
