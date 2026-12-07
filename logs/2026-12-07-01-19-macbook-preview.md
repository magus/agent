# macbook preview

## Context

Running the gallery rebuilt Agent for tests. It left the MacBook and Agent Manual running
older previews. An earlier manual simulator build also omitted the workspace service address.

## Decisions

Use the same built-in address and public certificate for every app build. Install and relaunch
both manual previews when a screen is ready for review.

## Changes

- The Rust client includes the service address and pinned public certificate at compile time.
  Apple packaging no longer takes a service configuration argument.
- Welcome and the chat client use the same endpoint. The chat isolation test supplies its own
  service so background discovery stays within the test.
- The UI suite still launches Agent against a disposable loopback service. That service rejects
  the first membership request and answers Retry.
- Published the signed Mac app to dist and relaunched it in the background. Installed and
  relaunched the simulator build on Agent Manual.

## Verification

- Verified the Mac signature and compared the entire dist bundle with the signed build. The
  running AgentApp and desktop_service processes came from that bundle.
- Compared the installed simulator executable to the build output and checked its running path.
- Codex Computer Use showed both workspace buttons on the MacBook. The simulator capture showed
  the same two actions. Both previews completed the membership lookup with the built-in endpoint.
