# Passwordless workspaces

The service hosts independent workspaces. Each has its own chats, ChatGPT connection, device
grants, and allowed tool targets. The migration preserved the original 41 chats and 11 images.
The [migration and recovery log](../../logs/2026-11-27-02-06-passwordless-workspaces.md)
records the isolation tests, restore rehearsal, and lost-device drill.
The [linking log](../../logs/2026-11-28-05-34-workspace-linking.md) covers the Mac and iPhone flows.

## Access

A public workspace ID or invite link identifies where to request access. An existing admin
reviews the device name and requested grants. A workspace secret key can authorize enrollment
directly. A request can wait for approval for ten minutes, including across a service restart.
The requester and reviewing admins see the time left until the same deadline. The requesting
device can be offline when an admin decides. Replacing the secret key keeps the public ID and
existing grants. Revoke a lost device separately.

One installation has one device identity and can belong to multiple workspaces. In each workspace:

- **Admin** can open chats, manage the ChatGPT connection, approve devices, and replace the key.
- **Tool** lets the service run enabled tools on that device. The service checks the workspace
  grant and the conversation’s allowed targets. The device enforces its local permissions.

A Mac can hold either or both grants. iPhone currently supports Admin only. Linked devices
shows both grants for each device that has them. Removing Admin on one Mac leaves its Tool grant
and other devices’ access intact. The last admin needs the secret key to remove its own access.

Two workspaces can enable the same Mac for tools. Shell commands and computer use on that Mac
have the access of its macOS account. Both workspaces can therefore reach files available to
that account. This also matters when the account runs the Agent service and can read its data.
