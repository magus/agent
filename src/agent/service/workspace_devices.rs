use super::workspace_registry::{DeviceAccess, Workspace, WorkspaceDevice};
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
    pub(super) fn update_device(&mut self, change: DeviceChange) -> io::Result<Value> {
        let id = &change.device_id;
        let previous = &change.previous;

        // Another Admin may have edited this device while the form was open.
        let unchanged = self
            .device_by_id
            .get(id)
            .is_some_and(|device| device.name == previous.name && device.access == previous.access);
        if !unchanged {
            return Ok(json!({"status": "changed"}));
        }

        let name = change.updated.name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.contains(char::is_control) {
            return Err(io::Error::other("Invalid device name"));
        }
        if name != previous.name && self.name_taken(name, id) {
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

        if let Some(device) = self.device_by_id.get_mut(id) {
            device.name = name.to_owned();
            // Removing both roles keeps this device in the workspace.
            device.access = access;
        }
        Ok(json!({"status": "saved"}))
    }

    pub(super) fn grant_access(&mut self, device: &Target, access: &DeviceAccess) {
        // A later invite or key recovery must preserve the name an Admin chose.
        let name = self.enrollment_name(device);
        let member = self
            .device_by_id
            .entry(device.id.clone())
            .or_insert_with(|| WorkspaceDevice {
                name,
                access: DeviceAccess::default(),
                endpoint: None,
            });
        member.access.admin |= access.admin;
        member.access.tool |= access.tool;
    }

    pub(super) fn is_admin(&self, device: &str) -> bool {
        self.device_by_id
            .get(device)
            .is_some_and(|device| device.access.admin)
    }

    pub(super) fn last_admin(&self, id: &str) -> bool {
        self.is_admin(id)
            && self
                .device_by_id
                .values()
                .filter(|device| device.access.admin)
                .count()
                == 1
    }

    pub(super) fn key_matches(&self, key: &str) -> bool {
        format!("{:x}", Sha256::digest(key.as_bytes())) == self.secret_key_hash
    }

    fn name_taken(&self, name: &str, id: &str) -> bool {
        let folded = name.to_lowercase();
        self.device_by_id
            .iter()
            .any(|(other, device)| other != id && device.name.to_lowercase() == folded)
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
