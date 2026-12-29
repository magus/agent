# Direct device tools

Open **Agent → Devices…** on each Mac, or **Devices…** in the settings (gear) menu. The list includes
known and discovered devices, with connection status beside each name. Under each name, **This device
can use it** means this device may run tools there; **It can use this device** means that device may
run tools here. Choose **Request access** from a device's options menu, then **Allow** on the receiving
device. Approval grants control in that direction only.

**Stop using this device** removes only this device's access to it. **Revoke its access** removes only
that device's access here. It also prevents repeated requests from prompting again. To accept a new
request after declining or revoking access, choose **Allow new requests** from its options menu.
This allows another request, not control of the Mac.

The refresh icon scans for devices. **Add device** accepts an IP address or hostname, verifies the
endpoint, and shows its name without granting access. A hostname can include a port, such as
`joahs-mac-mini:47322` for the central service. Tailscale currently supplies discovery and address
verification; execution devices use port 47321. Hostname lookup can use its device list when system DNS fails.
The options menu also shows the device's address and identity.

The default device name is the macOS computer name. Saving a name under **This device** sets an
Agent-specific override.

For a registered device, select its name in **Devices**. The name applies on this
controller, including device pickers and CLI host lookup. **Use reported name** restores the name
the peer supplies. A saved name survives discovery and pairing refreshes. Identity and grants
still use the certificate ID.

Use **Pair manually** if discovery is unavailable. Copy an invitation from the target, paste it on
the controller, and approve the request on the target. Invitations expire after 10 minutes.

The running app owns the identity in Keychain. The command client uses its private local socket.
No ChatGPT account or inference is involved.

## Discovery and identity

Agent reads Tailscale's device list and WhoIs identity. Public discovery metadata contains the
device name, certificate, and supported tools. It travels inside Tailscale's encrypted connection.
Agent checks the stable Tailscale device ID and direct address, then uses a pinned TLS handshake to
verify the Agent private key. Pairing checks the requesting address and verifies that endpoint's
private key too. A device name alone never grants access.

Tool requests use TLS 1.3 with approved client certificates through rustls. Requests use length-prefixed JSON. A file transfer streams the declared file bytes over the same connection. Discovery and pairing do not grant tool access. Existing approved
certificates are not replaced when a new device appears at the same address.

## Client

On the service host, send a device request as JSON.

```sh
agent service device request.json
```

List devices with `{"operation":"list"}`. Use a unique device name or its full identity as `host`.
Check the target and its supported tools with this request.

```json
{"operation":"call","host":"mac-mini","request":{"operation":"info"}}
```

Submit a shell request with a fresh UUID. Submission returns before execution finishes.

```json
{
  "operation": "call",
  "host": "mac-mini",
  "request": {
    "operation": "submit",
    "id": "6df42171-9a01-4ac6-a96e-f330617bad4d",
    "tool": {
      "tool": "shell",
      "command": "pwd",
      "cwd": "/Users/joah",
      "timeout_ms": 30000
    }
  }
}
```

For computer use, replace `tool` with
`{"tool":"computer","action":{"operation":"capture"}}`.
Other actions follow the [desktop service requests](../app/desktop_service/README.md#requests).
Computer results return capture metadata and a `file` object with the device ID and JPEG path.
Pass that object as the source of a copy to download the same image after a disconnect.

Retrieve the result with the same `host` and
`"request":{"operation":"status","id":"6df42171-9a01-4ac6-a96e-f330617bad4d"}`.
Use `cancel` instead of `status` to request cancellation.

## Execution rules

- Reusing a handle with the same request returns its existing status or result. A changed request is
  rejected. Each caller has its own handles. They and their results survive restarts.
- Commands continue when the client disconnects. If the target app stops before saving a result,
  the request becomes `interrupted` on restart and is not rerun.
- Cancellation kills a running shell's process group. A desktop action already sent cannot be undone.
  It keeps its real result.
- The last 20,000 characters of each output stream are kept, and `truncated` says if any were dropped.
  Commands require an absolute working directory. `timeout_ms` is optional, up to 24 hours. Processes
  that remain in the shell's process group stop with the command.
- Each device accepts at most 16 running requests. This is a resource limit, not desktop scheduling.
- Revocation prevents new requests, including result retrieval. It does not undo or stop work already
  accepted. Cancel that work before revoking if needed.
- Requests and results are private files under `~/Library/Application Support/Agent/tool_calls/`
  on the Mac that runs the tools. The [workspace service](../../../docs/central-service.md#files) keeps
  its own copy of each workspace call. iPhones keep none. They can contain command output and
  screenshots.
- A day after a call ends, its request, output and screenshot are deleted in both places. A small
  record keeps how it ended, so repeating the call says the result was deleted and runs nothing. The
  check runs at startup and every hour. A call without a saved result is kept, since it may still run.
