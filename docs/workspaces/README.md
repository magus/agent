# Passwordless workspaces

The service hosts independent workspaces. Each has its own chats, ChatGPT connection, device
grants, and allowed tool targets. The migration preserved the original 41 chats and 11 images.
The [migration and recovery log](../../logs/2026-11-27-02-06-passwordless-workspaces.md)
records the isolation tests, restore rehearsal, and lost-device drill.
The [linking log](../../logs/2026-11-28-05-34-workspace-linking.md) covers the Mac and iPhone flows.

## Access

An Admin chooses which roles to offer in an [invite](../central-service.md#link-a-device).
The recipient can request those roles. An Admin reviews the device name and roles in **Devices**.
The request expires after ten minutes, even if the service restarts. Both devices show the time
left until the same deadline. The requesting device can be offline when an Admin decides.

The workspace secret key grants Admin access without approval. Replacing it keeps the workspace
ID, existing roles and pending requests. If you lose a device, remove its roles separately.

One installation has one device identity and can belong to multiple workspaces. In each workspace:

- **Admin** can open chats, manage the ChatGPT connection, approve devices, and replace the key.
- **Tool** lets the service run enabled tools on that device. The service checks the workspace
  grant and the conversation’s allowed targets. The device enforces its local permissions.

Mac and iPhone can have both roles, either role or neither. Tool access only covers tools
the device provides. **Devices** shows each granted role beside the device name.
Removing both roles keeps the device in the workspace. Removing the last Admin role requires
the saved secret key. If you lost the key, replace it before removing the role.

Device names must be unique within a workspace. If a new device has a name already in use,
the service adds a number. Only an Admin can change a name. The checkmark saves the name
and roles together.

Two workspaces can enable the same Mac for tools. Shell commands and computer use on that Mac
have the access of its macOS account. Both workspaces can therefore reach files available to
that account. This also matters when the account runs the Agent service and can read its data.
