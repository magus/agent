use crate::protocol::ModelSettings;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

pub(super) struct MessageDelivery {
    path: PathBuf,
    pending: Mutex<BTreeMap<String, Delivery>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedDeliveries {
    Legacy(Delivery),
    ByConnection(BTreeMap<String, Delivery>),
}

impl MessageDelivery {
    pub fn load(path: PathBuf) -> io::Result<Self> {
        let mut pending = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice(&bytes)? {
                SavedDeliveries::Legacy(item) => {
                    BTreeMap::from([(item.service_host.clone(), item)])
                }
                SavedDeliveries::ByConnection(items) => items,
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error),
        };
        for delivery in pending.values_mut() {
            delivery.failure = Some("Delivery not confirmed. Retry this message.".into());
        }
        Ok(Self {
            path,
            pending: Mutex::new(pending),
        })
    }

    pub fn pending(&self, connection: &str) -> Option<Delivery> {
        self.pending.lock().unwrap().get(connection).cloned()
    }

    pub fn begin(&self, proposed: Delivery) -> io::Result<Delivery> {
        let mut pending = self.pending.lock().unwrap();
        let mut delivery = proposed;
        if let Some(existing) = pending.get(&delivery.service_host) {
            if existing.request.id != delivery.request.id
                || existing.request.message_id != delivery.request.message_id
            {
                return Err(io::Error::other(
                    "Retry the pending message before sending a different one.",
                ));
            }
            delivery = existing.clone();
        }
        delivery.failure = None;
        let mut next = pending.clone();
        next.insert(delivery.service_host.clone(), delivery.clone());
        super::chat_client::save_json(&self.path, &next)?;
        *pending = next;
        Ok(delivery)
    }

    pub fn migrate_connection(&self, old: &str, connection: &str) -> io::Result<()> {
        let mut pending = self.pending.lock().unwrap();
        let Some(mut delivery) = pending.get(old).cloned() else {
            return Ok(());
        };
        if pending.contains_key(connection) {
            return Err(io::Error::other("Workspace already has a pending message"));
        }
        let mut next = pending.clone();
        next.remove(old);
        delivery.service_host = connection.into();
        next.insert(connection.into(), delivery);
        super::chat_client::save_json(&self.path, &next)?;
        *pending = next;
        Ok(())
    }

    pub fn discard_for(&self, connection: &str) -> io::Result<()> {
        let mut pending = self.pending.lock().unwrap();
        if !pending.contains_key(connection) {
            return Ok(());
        }
        let mut next = pending.clone();
        next.remove(connection);
        if next.is_empty() {
            fs::remove_file(&self.path)?;
        } else {
            super::chat_client::save_json(&self.path, &next)?;
        }
        *pending = next;
        Ok(())
    }

    pub fn failed(&self, connection: &str, error: &io::Error) {
        if let Some(pending) = self.pending.lock().unwrap().get_mut(connection) {
            pending.failure = Some(error.to_string());
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Delivery {
    pub service_host: String,
    pub request: DeliveryRequest,
    #[serde(default)]
    pub failure: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct DeliveryRequest {
    pub action: String,
    pub id: String,
    pub message_id: String,
    pub prompt: String,
    #[serde(flatten)]
    pub settings: ModelSettings,
}
