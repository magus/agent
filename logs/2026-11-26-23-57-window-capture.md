# Capture a paired Mac window

## Context

The mini's Settings pane was covered. Capturing it previously needed a shell window lookup,
screencapture, and a separate SSH file copy. Full desktop jobs embedded a base64 JPEG.

## Decisions

- Use the existing computer action with an optional window ID. List app windows separately.
- Keep submit and status available for recovery. The CLI waits and downloads a JPEG.
- Store a device and file path in capture results and encode images when building a model request.

## Changes

- Added windows and capture commands to the Mac app and the computer tool.
- Reused the paired transfer protocol for CLI downloads and checksum-verified conversation images.
- Documented the CLI and added the deployment verification rule to AGENTS.md.
- Split local client code by responsibility: sending commands, serving the socket, request types,
  and capture commands. The module root contains only declarations and exports.
- Matched the single-export filenames to run_capture, start_admin, and wait_for_job. Used the
  same client function names at their definitions, exports, and call sites.

- Moved copy and stream request types into named files. The file transfer module root now
  contains only module declarations and re-exports.

## Verification

- Built and signed the Mac app. All 77 Rust tests passed, including screenshot transfer and model
  request encoding. An independent review identified a missing-image history issue and a need to
  record the completed job before downloading. Both fixes are included.
- Installed the Developer ID signed build on the MacBook and mini. Verified the mini's three
  running executables against the local build hashes. The first rollout restored the old bundle
  because the health check matched the helper's command line without its arguments. Checked its
  parent PID instead, retried, and verified the restarted central service as well.
- The previous mini build had no paired file transfer. Its paired shell fetched the signed
  archive from a temporary, mini-only tailnet download and checked its SHA-256 before install.
- With Tailscale SSH disabled, the new CLI returned a 1920 × 1080 desktop and the covered
  715 × 625 System Settings pane. Visually checked both on the MacBook and confirmed an invalid
  window ID failed without creating a file. Verified Tailscale SSH returned to its original state.
- A completed window job returned 515 bytes of JSON without inline image bytes. Two downloads from
  that job matched byte for byte. Formatting, Clippy, and the iOS Simulator Rust check passed.

- After Noah relocked the mini, both captures reported locked. Visually verified the 1920 × 1080
  desktop and the covered 715 × 625 Automation pane in Settings. The mini reported Tailscale SSH
  disabled before and after capture and enabled again after restoration.
