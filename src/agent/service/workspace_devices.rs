use super::workspace_registry::{DeviceAccess, Workspace};
use crate::protocol::Target;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DeviceChange {
    device_id: String,
    previous: DeviceDetails,
    updated: DeviceDetails,
    recovery_key: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceDetails {
    name: String,
    access: DeviceAccess,
}

impl Workspace {
    pub(super) fn update_device(&mut self, actor: &str, change: DeviceChange) -> io::Result<Value> {
        let id = &change.device_id;
        let current = self.access_by_device.get(id);
        let current_name = self.device_name(id);

        // Another Admin may have edited this device while the form was open.
        if current != Some(&change.previous.access) || current_name != change.previous.name {
            return Ok(json!({"status": "changed"}));
        }

        let name = change.updated.name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.contains(char::is_control) {
            return Err(io::Error::other("Invalid device name"));
        }
        if name != current_name && self.name_taken(name, id) {
            return Ok(json!({"status": "name_taken"}));
        }

        let access = change.updated.access;
        if !access.admin && self.last_admin(id) {
            let Some(key) = change.recovery_key else {
                return Ok(json!({"status": "changed"}));
            };
            if !self.key_matches(&key) {
                return Ok(json!({"status": "key_mismatch"}));
            }
        }

        if name != current_name {
            self.name_by_device.insert(id.clone(), name.to_owned());
        }
        if change.previous.access != access {
            // Removing both roles keeps this device in the workspace.
            self.access_by_device.insert(id.clone(), access);
            self.record_access("update", actor, id);
        }
        Ok(json!({"status": "saved"}))
    }

    pub(super) fn grant_access(&mut self, device: &Target, access: &DeviceAccess) {
        // A later invite or key recovery must preserve the name an Admin chose.
        if !self.name_by_device.contains_key(&device.id) {
            let name = self.enrollment_name(device);
            self.name_by_device.insert(device.id.clone(), name);
        }
        let grant = self.access_by_device.entry(device.id.clone()).or_default();
        grant.admin |= access.admin;
        grant.tool |= access.tool;
    }

    pub(super) fn is_admin(&self, device: &str) -> bool {
        self.access_by_device
            .get(device)
            .is_some_and(|grant| grant.admin)
    }

    pub(super) fn last_admin(&self, id: &str) -> bool {
        self.is_admin(id)
            && self
                .access_by_device
                .values()
                .filter(|grant| grant.admin)
                .count()
                == 1
    }

    pub(super) fn key_matches(&self, key: &str) -> bool {
        format!("{:x}", Sha256::digest(key.as_bytes())) == self.recovery_verifier
    }

    fn device_name(&self, id: &str) -> &str {
        self.name_by_device
            .get(id)
            .map(String::as_str)
            .unwrap_or("Device")
    }

    fn name_taken(&self, name: &str, id: &str) -> bool {
        let folded = name.to_lowercase();
        self.access_by_device
            .keys()
            .any(|other| other != id && self.device_name(other).to_lowercase() == folded)
    }

    fn enrollment_name(&self, device: &Target) -> String {
        let name: String = device
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(64)
            .collect();
        let base = if name.trim().is_empty() {
            "Device"
        } else {
            name.trim()
        };
        let mut candidate = base.to_owned();
        let mut number = 2;
        while self.name_taken(&candidate, &device.id) {
            let suffix = format!(" {number}");
            let stem: String = base.chars().take(64 - suffix.len()).collect();
            candidate = format!("{}{suffix}", stem.trim_end());
            number += 1;
        }
        candidate
    }
}

#[cfg(test)]
#[path = "workspace_devices_test.rs"]
mod workspace_devices_test;
