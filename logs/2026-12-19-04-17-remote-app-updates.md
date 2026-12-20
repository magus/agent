# Remote development updates

## Context

Deploy our signed development build of Agent.app to another Mac in one command.
Restore the previous build if startup fails, even if the sender disconnects.
Group development and distribution apps under `.build/` and retire the unused `dist/` folder.

## Decisions

- Use Tailscale SSH. The paired prototype added a protocol and depended on Agent to
  receive its own repairs. Keep deployment outside Agent and leave device trust alone.
- A restart can interrupt tools and transfers. The installer blocks concurrent installs.
  The workspace service runs separately. Later crashes, power loss or a killed installer
  can require manual recovery.
- Stop the simulators in the disposable gallery VM. A clean Mac took 153 seconds to
  boot under load. Keep the 350 ms host responsiveness guard. It stopped one overloaded
  run. Nine launches can take 270 seconds, so the whole test allows 600.

## Changes

- Removed the completed remote update plan and its TODO entry. The deployment
  instructions and [rollback test guide](../docs/tests/tests.md#remote-app-updates) remain.
- The [Rust installer](../packaging/macos/deploy.rs) sends itself and the app. The
  receiver checks the archive and both signed builds. A separate process swaps the
  apps, checks startup and handles rollback. See
  [sign-in and recovery](../packaging/macos/README.md#deploy-to-another-mac).
- Open a closed app in the background to check desktop access. Accept a denial only
  if the old helper also reported one. Verify the code for each new pair of processes.
  Check their paths, state and window list replies for 10 seconds within 30 seconds.
- The [Apple builder](../packaging/apple/build_app.py) groups apps under
  `.build/native/<platform>/development/` and `.build/native/macos/distribution/`.
  Each build has its own folder for the app and its build inputs. Removed the root
  `dist/` directory and its ignore rule. The gallery has a separate output folder.
- Copy the chosen app under the shared platform lock. For an explicit path, use the
  lock one folder above its build type. Keep Cargo's deploy metadata out of the app build.

## Verification

- Checked the staged build changes separately. The runner passed its shell syntax
  check. Six build path and app metadata cases and three invalid flag cases passed.
- Checked signatures and build markers for all four outputs. Verified the running
  MacBook app, its helper and Agent Manual. The normal VM and deployment test copies
  matched the signed builds. The sender rejected a busy build by absolute path,
  repo-relative path and filename. Five host tests, lint and 20 competing builds passed.
- Reproduced false success with a suspended app and false failures checking a closed
  app or busy helper. One signature check took 5.55 seconds. Short limits on first
  replies caused timeouts. The [VM test](../packaging/macos/deploy_test.rs) now holds
  the helper busy for seven seconds.
- `tests/run.sh mac-update` passed twice on the same code in fresh guests (273 and 188
  seconds). Each run rejected five invalid inputs and restored the previous build
  after a delayed exit, a suspended app and a stalled helper with the sender gone.
  Two more installs passed in each VM. Only disposable VMs ran destructive tests.
- Reproduced a race with another build folder. The sender rejected the busy copy
  after the fix. Two competing test builds preserved the chosen output in 20 of 20
  trials. An offline receiver verified the signed archive against the original.
- Five host tests, the VM recovery check, lint and local links passed. Verified both
  build orders and 13 flag combinations. Agent Manual ran the intended development
  build. No physical iPhone install or full UI suite.
- `cargo run -p deploy -- joah@joahs-mac-mini` reused the MacBook build. The final
  installer also sent the explicit path. Both Macs ran the intended app and desktop
  helper. The bundled CLI matched and desktop access worked.
  The mini's device settings and workspace service stayed unchanged, including PID 55656.
  The final log ID is `c157a9fa-6d69-4d42-be7b-b9064d3c66a4`. The earlier backup remains at
  `~/Applications/.agent-bootstrap-zVfnHLfO/Agent.app`.
