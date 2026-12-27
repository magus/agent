# Service storage

- [Central service files](../docs/central-service.md#files)

## Context

Noah deleted the Mac mini's `Agent` data folder on purpose and asked what the service stores, why,
and whether the layout was right. One workspace was spread over `workspaces.json`, `devices.json`
and its own folder, inside the Mac app's folder. If the folder was deleted while the service ran,
the service kept the old data in memory and could write it back. Noah approved the new layout
and starting the mini empty.

## Decisions

- Keep one folder per workspace with one `workspace.json`, so deleting the folder deletes the
  workspace. Give the service its own `AgentService` folder and log, apart from the Mac app.
- Stay with JSON files. There is one process and a few kilobytes that Noah can open and read. Move
  to a database when chats return or the service runs as several hosted copies.
- Treat the disk as the truth. A workspace whose file is gone is forgotten on the next request. If
  the whole folder goes, the service stops and launchd starts it again empty.
- Use the workspace folder to decide which ChatGPT logins to keep. A sentinel file in the folder
  would be deleted with it. The Keychain name already contains the workspace ID.
- Never remove the service identity. Every app build trusts its certificate.
- Refuse to start when a `workspace.json` cannot be read. Skipping it would remove its login.
- Save a device's address and certificate in each workspace that uses its tools. A new address
  updates all of them.
- Keep the request names the apps send, such as `recovery_verifier`, so only the files change.

## Changes

- Added `workspace_files.rs`, `service_paths.rs` and `saved_logins.rs`. Reshaped
  `workspace_registry.rs` around `device_by_id`, `device_request_by_id` and `invite_by_id`.
- Dropped `workspaces.json`, the service's `devices.json` and `requests/`, `chatgpt-host-id`,
  `access_history` and the old single-workspace paths, including the ones in the Mac client.
- Only a Mac that runs tools creates `requests/`. It stays in `Agent/requests/`. iPhones used
  to create an empty one too.
- Moved the gallery's test workspaces to the new files.
- Documented the files and how to delete a workspace.
- Updated the Mac mini's workspace service and started it empty. This removed the “Bright Arch”
  workspace and the old `com.iamnoah.agent.service.chatgpt` login. The service identity stayed.
  The mini's desktop Agent.app is still the December 20 build.

## Verification

- 133 non-UI tests passed, with one ignored. New tests cover the saved file, restoring a Mac's
  tools after a restart, deleting one or all folders while the service runs, and login cleanup.
- Ran the real service in a temporary home folder. It created only `service.sock` there, refused
  a second copy, stopped 1.2 s after its folder was deleted and started again empty.
- Lint and the iPhone type check passed. The iPhone check caught a leftover attribute that had
  removed a shared module from iPhone builds.

- `tests/run.sh` took 391 s. All 18 Mac and 17 iPhone UI tests passed, and all 79 existing
  references matched. It exits 1 because the six Clients captures have no references yet. They
  are identical to the ones from the first full run.
- The installer verified the MacBook app and Agent Manual. The mini runs the same signed binary
  as the MacBook app, and its certificate matches the one the apps trust.
- In Agent Manual, created a temporary workspace on the mini. Clients showed “No clients”,
  including after a service restart, and the mini held one `workspace.json`. Deleted that folder
  while the service ran. It did not come back.
- The MacBook app's window was not checked against the mini. Its screen access prompt timed out.

## Follow-ups

- Let an Admin delete a workspace from the app. The service side is now removing one folder.
- A chat that is still running when its workspace folder is deleted could recreate the folder
  without `workspace.json`. No current app can start chats. Settle this when they return.
