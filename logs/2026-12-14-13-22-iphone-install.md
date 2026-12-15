# Remote iPhone install

## Context

Noah wants to try the latest Agent build away from home. The phone is on Tailscale, but Xcode
cannot reach it. After confirming the private install worked, he asked for a repo command.

## Decisions

- Reuse the signed development app. Serve it for one hour and accept only the selected phone's
  Tailscale addresses. Keep the test artifacts in the dated scratch folder.
- Use `install_iphone` consistently for the command and its package. Keep the documented
  command working from any directory.

## Changes

- Retired the unused DCSS phone server at Noah's request and reused its private HTTPS address.
- Packaged the signed app under `Payload/Agent.app` in an IPA. Added a Safari install page
  and manifest in [scratch](../.scratch/2026-12-14-13-22-iphone-install/).
- Started Tailscale Serve in the foreground with TLS and PROXY protocol v1 on port 443.
  The local server checks the phone's IPv4 and IPv6 addresses and exits after an hour.
  The route lasts only for that session. No persistent hosting settings are needed.
- Added [install_iphone.py](../packaging/apple/install_iphone.py). It takes the Tailscale name
  of one online iOS device and resolves its current addresses. The signed app, manifest, and
  icon stay in memory for the download. The optional `--debug-tools` flag includes replay.
- Keep the launcher beside the other Apple commands. Group the command logic, download
  server, package builder and install page in [install_iphone/](../packaging/apple/install_iphone/).

## Verification

- Confirmed that the DCSS process exited and its Tailscale route was removed.
- Verified the Agent signature and the iPhone's registration in the embedded profile.
- Extracted the IPA, compared it with the original, and verified its signature again.
- Tested the manifest, full download, byte ranges, address filter, and expiry locally.
  The live HTTPS certificate passed validation. The Mac received HTTP 403 for both the page
  and the IPA, as expected.
- Noah confirmed installation on his iPhone. The first server sent the full 12,930,184 bytes.
- The repo command refused to replace that route, then started successfully after it closed.
  The new IPA matched the signed app after extraction. Control-C stopped the route and
  the next command could reuse port 443.
- All five installer tests passed after the package move, including launching `--help`
  from outside the repo. Checked the build, signature and package paths with mocks.
