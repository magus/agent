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

List a paired Mac's windows, then capture the desktop or a window by ID. The CLI waits for the
job, copies the JPEG to the caller over the paired connection, and prints the local path, dimensions,
and lock state. Choose a new output path for each file.

```sh
agent windows --device "mac-mini"
agent capture --device "mac-mini" --output desktop.jpg
agent capture --device "mac-mini" --window-id 2191 --output settings.jpg
```

For low-level device commands, save a request as JSON and run it through the installed app.

```sh
dist/Agent.app/Contents/MacOS/agent --device request.json
```

Copy files with `agent --copy copy.json`. The request names a device and path for each end.
See the [file transfer format and example](../../../docs/plans/file-transfer/README.md).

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
      "timeout_seconds": 30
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

- Reusing a request ID with the same owner and payload returns its existing status or result.
  A changed payload or owner is rejected. IDs and results survive app restarts.
- Commands continue when the client disconnects. If the target app stops before saving a result,
  the request becomes `interrupted` on restart and is not rerun.
- Cancellation kills a running shell's process group. A desktop action already dispatched cannot
  be undone; its result records `cancellation_requested` if cancellation arrived too late.
- Shell output is capped at 1 MiB per stream and reports truncation. Commands require an absolute
  working directory and a timeout of 1–86400 seconds. Processes that remain in the shell's process
  group stop with the command.
- Each device accepts at most 16 running requests. This is a resource limit, not desktop scheduling.
- Revocation prevents new requests, including result retrieval. It does not undo or stop work already
  accepted. Cancel that work before revoking if needed.
- Requests and results are private files under `~/Library/Application Support/Agent/requests/`.
  They can contain command output and screenshots. Automatic retention cleanup is not implemented.
