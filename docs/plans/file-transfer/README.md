# File transfer

## Status

Implemented in the paired device service. The Mac CLI and model tool use the same relay.
The integration test copies a directory containing a 65 MiB executable over three paired
loopback endpoints and checks each destination independently.

- [x] Add a `copy` operation to the paired device connection, with a device and path on both ends.
- [x] Send files in chunks and verify each transfer with a SHA-256 hash.
- [x] Preserve file mode, including the executable bit, and support directories.
- [x] Keep a free-space reserve on the destination (5 GB by default).
- [x] Show each transfer in the conversation and history like a shell call.
- [x] Add a development CLI command next to `--device` / `--service-device`.
- [x] Add a model tool that uses the same operation.
- [x] Verify a transfer larger than 64 MiB, an executable, and a directory, in every direction
      (upload, download, device to device), without SSH.

## Design

Use Agent's existing paired TLS device connection (`RemoteRequest` in
`src/agent/devices/device_service/remote_request.rs`). The copy request uses the same listener, certificates, and directional grants. This also covers the file transfer step in the
[remote maintenance plan](../remote-maintenance/README.md), whose update staging can build on it.

### API

One symmetric `copy` operation. Both ends name a device and a path:

```json
{
  "source": { "device": "macbook", "path": "/Users/noah/build/Agent.app" },
  "destination": {
    "device": "mini",
    "path": "/Users/noah/Applications/Agent.app"
  },
  "overwrite": false
}
```

- The same call covers upload, download, and device to device. Nothing assumes the caller is one
  of the two ends.
- `"device": "local"`, or leaving `device` out, means the machine running the call.
- An existing destination is refused unless `overwrite` is `true`.
- The CLI and model tool may add conveniences, such as a destination ending in `/` meaning "into
  this folder". The operation itself takes exact paths.
- The result reports the final path, size, file count, and SHA-256 of what was written.

For device to device, the caller relays: it reads chunks from the source and writes them to the
destination over connections it already has. That keeps directional grants unchanged; the two
devices need no grant to each other.

### Permissions

Shell access already gives full filesystem access, so a separate gate for transfers would add no
real protection. A transfer touches two machines, so the rule is: **the caller needs shell-level
access on both the source and the destination device.** Use the same directional device grants as
the shell tool. Add no directory restriction or extra approval beyond that.

The central service confines its transfer paths to a dedicated folder. iPhone clients do not
serve direct file reads or writes.

The CLI is run by a person on the local machine, so its local end needs no grant.

### Chunking and integrity

A length-prefixed JSON manifest describes the tree and each file's size. The source streams the
declared file bytes over the paired TLS connection. The relay forwards up to 256 KiB at a time.
A JSON trailer carries the source SHA-256. For one file the digest covers its bytes. For a tree it
covers the ordered manifest followed by the file bytes. The destination verifies the digest before
publishing and the relay checks the final receipt. The existing JSON message limits still apply.

The destination stages the copy on its own volume. Shell-less devices keep staging outside their
accessible transfers folder. A failed or disconnected transfer leaves the final path intact until
publication. An atomic rename publishes the verified result, including replacement of an existing
directory when overwrite is enabled.

### Metadata and directories

Entries retain their read, write, and execute permissions. The manifest supports directories,
regular files, and relative symbolic links that resolve inside the copied tree. Each manifest is
limited to 32,768 entries and 4 MiB. The file count includes regular files.

### Free disk space

The destination checks that the entire transfer fits while leaving 5 GB free by default. Set
`AGENT_TRANSFER_RESERVE_BYTES` in the destination process to change the reserve. The receiver
checks available space again before each write and before publishing the copy.

### Visibility

Transfers must be as visible as the shell commands they replace. Each transfer appears in the
conversation and its history like a shell call, showing source and destination (device and path),
size, file count, SHA-256, and outcome, including refusals and failures.

### Two ways in

- A CLI command for development work, beside the existing `--device` and `--service-device`
  request commands, so routine transfers don't need scratch scripts or SSH.
- A model tool that calls the same operation, available wherever the shell tool is.

Save the API example above as `copy.json`. Run `agent --copy copy.json` through the Mac app
executable. The CLI accepts a paired device ID or unique name. The model tool takes device IDs.
Older peers must be updated before they can send or receive a copy.

## Proposed workspace files

A Mac can put a file in its workspace on the Agent service. Later, an iPhone can download it
and choose a destination in Files. Only the service and the device doing the current transfer
need to be online. Keep the path relative to the workspace so moving the service preserves it.

Build on the service's existing per-workspace transfers directory. Check workspace access for
uploads and downloads, including when the caller already knows the path. A tool-only grant on a
device allows the workspace to use its tools. It should confer no right to browse workspace files.

Verify by uploading from a Mac while the iPhone is offline, disconnecting the Mac, and saving the
same bytes to Files from the iPhone. Verify that another workspace cannot read that path.
Decide how people find files separately. Account for files already stored on devices.
