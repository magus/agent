# Welcome motion

## Context

Noah often skipped the greeting by accident. Ignore taps and clicks during playback.

Noah wants the orbs to keep circling during a slow lookup. Choose the ending before the
collision. Group the source by purpose, keep the shader with Welcome, separate the native
layout and share timing and particle values between Swift and Metal.

Noah quit Agent with ⌘Q and relaunched it on the Mac. The workspace opened without the greeting.

Noah wants both endings to share the nod and ripple. Replace the workspace fade with a
wave that reveals the live workspace as Agent sinks into the surface. Keep the two pearls
and button lift for the other ending.

With a workspace, the two button pearls flew down and disappeared into empty space.
Noah wants the nod to reveal the workspace directly on Mac and iPhone. He also wants the
updated build installed on his physical iPhone 18 Pro.

Noah noticed a flash between the animated icon and the static artwork. Keep the animated
model through idle and touch. Compare the SVG shadows with the rendered version.

On the physical iPhone, a failed lookup ended the greeting with a connection error and disabled
all touch effects. Keep Welcome responsive when the workspace service cannot be reached.

Noah chose First Hello for the Mac and iPhone Welcome screen. He approved the 790 ms lift
in Take 9 and asked for the full animation and touch responses on both platforms.

## Decisions

- Keep the approved Welcome and Join references with the animation. The greeting keeps
  the Metal icon on screen. The SVG supplies the app icon and the static fallback.
- Keep “Service unavailable” as the state name in the wireframe and gallery. Show a simple
  toast above the two workspace actions. An inline message changed the layout and hid how
  the error appears. Use a placeholder for the icon so changes to app artwork stay in the app.
- Use Welcome for the shipping source files. Keep First Hello as the name of the motion study.
- Run the lookup and the entrance together. If the first frame is more than 808 ms old
  and the lookup is still pending, keep the orbs circling. Blend into and out of rotation
  over 240 ms to preserve velocity. Keep the original collision, nod and endings.
- If someone presses Escape on Mac while waiting, show progress until the request finishes.
  A lookup error still leads to the interactive choices.
- Keep the cold launch behavior. The original debug installer left the standard Mac app
  in `dist/` untouched. Both builds now use [the same path](2026-12-14-12-32-debug-overlay.md).
- Hold the last Metal frame while idle. Use the same porcelain, silhouette and shadows
  throughout. The static artwork also supplies the system app icon, so preview edits separately.
- For the final icon study, keep the continuous face shading. Soften the antenna shadow and
  reflections, match the tile edge, and compare file sizes and small previews before adoption.
- Three pearls orbit a common center and collide in a blue and gold burst. Agent waves and nods.
- At 3.99 seconds the tile and head reach the bottom of the nod. With a workspace, keep Agent
  centered and let the ripple reveal the workspace. Otherwise start the ripple, lift, and both
  pearl trails together. Use `cubic-bezier(0.2, 0.8, 0, 1)` over 790 ms for the lift.
- Keep the title still under the tile’s shadow. A separate mask left a visible black edge.
  Draw the trails in front of the tile. Land the pearls 280 ms apart and reveal both labels
  together so people can read both workspace choices.
- Play on every cold launch, including with an existing workspace or a failed connection.
  Resume without replay. Enable touch effects after the greeting ends. Keep Escape on Mac
  as a deliberate shortcut. Opening a sheet, Reduce Motion and VoiceOver take priority.
- Bring the three device pearls in from outside the viewport before they enter their orbits.

## Changes

- Enable the background gesture only after playback ends. Releasing a tap, click or drag
  used to finish the greeting immediately. Keep Escape on Mac and the normal playback deadline.
- Split the native layout into `WelcomeContent.swift` and the shared measurements into
  `core/WelcomeLayout.swift`. Group the animation, sound and rendering files in
  `animation/`, `audio/` and `rendering/`. Bundle `WelcomeShaders.metal` directly from
  the rendering folder and include its bytes in the build receipt. Name the chime actor
  and its file `WelcomeChime`.
- `WelcomePlayback` holds the inward motion before the burst and keeps the orbit turning.
  Both the orbs and their trails use the same rotation. Use the first lookup result to
  choose the ending. Supply particle counts and timing values to Metal from Swift.
- Updated the older `dist/Agent.app` that Noah launched. It lacked the workspace reveal.
  The debug app already had the new greeting. No animation changes were needed.
- In `AppNavigation.swift`, place the workspace under Welcome as soon as the lookup finds it.
  Block input and hide the workspace accessibility children until the greeting ends.
- Replaced the 620 ms workspace fade with the same 790 ms ripple as the button ending.
  In `WelcomeTouch.swift`, extend the wave to clear the farthest corner. In
  `WelcomeBackground.swift`, clear the dots behind the crest to uncover the live workspace.
  Keep the tile centered and shrink it by 6% on the `.interaction` curve.
  The workspace opens at 4.78 seconds. Recalculate the end time when the lookup finishes.
- In `WelcomeShaders.metal`, bend the light using the depth of each part of the sculpture.
  The tile goes under first, then the hands, antenna and face. Soften the eyes before
  the face disappears. Start the button pearls on the first frame after the nod.
- Skip both button pearls, their trails and the gaze that followed them in this ending.
  The original lift, title and workspace actions remain for new and offline users.
- Removed the transition to the exported app icon, including the intervening shader change
  to thinner stems and a radial gradient. Keep the paused Metal view mounted behind sheets
  and between gestures. Keep the static fallback for unavailable rendering or disabled motion
  at launch. Preserve the original timing and release the large light texture after the greeting.
- Tried broader shadows, warmer shading and a closer silhouette in a separate
  [SVG study][study]. The [app icon update](2026-12-14-23-59-polish-app-icon.md) was a separate change.
- The [polished SVG][polished] uses one continuous face gradient. Blended the antenna into
  the neck, adjusted the hand reflections and added a fine tile edge that darkens at the base.
- The first iPhone test film showed the paused tile staying high after the Join keyboard
  closed. Keep the Welcome layout fixed behind the sheet while its keyboard comes and goes.
- Run the membership lookup during the greeting. Previously a workspace or service error
  replaced Welcome immediately. Keep the choices hidden when a workspace will open.
- Keep the same layout and touch gestures after a failed lookup. Either button retries the
  connection. If that fails, show a short message above the buttons. If the lookup finds a
  workspace, open it. Otherwise continue with the selected action.
- Add 520 ms of travel before the orbit. Match each incoming velocity to its orbit. Extend
  the shader's drawing area and sample the same curve for each trail. Wait for the first
  rendered frame before advancing the clock so startup work cannot hide the entrance.
- Kept only the [notes](../docs/inspiration/2026-12-14-01-09-welcome-motion/README.md)
  in docs. The films, source archive, and chime stay in local `.scratch/`.
- Ported the study to shared Swift and Metal in `src/clients/apple/shared/screens/welcome/`.
  The animation measures the icon and workspace buttons. The original controls remain at rest.
- Use “Service unavailable” for the offline toast after a failed retry. Keep the wording
  with Welcome and the [single-line toast fix](2026-12-15-19-57-single-line-toasts.md) separate.
- Simplified the Welcome wireframe and the backdrop of the Join sheet. Removed the app
  artwork and custom dark theme. Welcome and Secret key now share a plain toast.
- A touch or click sends a ripple through the dots. Dragging guides Agent's gaze.
  Tapping Agent springs the antenna and plays two synthesized notes.
- Hid the measured buttons from input and accessibility until the labels are readable.
  Keep each native button in place as its shape finishes expanding. Replacing the button
  at that point caused a press to lose its target in both Mac and iPhone tests.
  Moved audio off the UI thread. Starting the engine during the greeting delayed iPhone suspension,
  so only an icon tap starts it.
- Present the Metal frame and SwiftUI title together. The first Canvas glow delayed the nod
  by 218 ms in the iPhone simulator. Moving the glow into the existing Metal pass brought
  the frame interval to 16–18 ms through the nod and lift.

## Verification

- Noah approved the gallery changes. Staged only the four Welcome and 20 Join screenshots.
  All 24 states already differed in the Dec 14 23:50 run before the app icon update.
  The full suite passed with 117 non-UI tests, 13 UI tests and all 42 captures matching.
  The gallery check passed. The installer verified the MacBook app and Agent Manual.
- Noah approved the simpler Welcome wireframe and shared toast for a separate commit.
- Checked both wireframe layouts in sandboxed Chrome. “Service unavailable” stayed visible
  after reload without moving either button. Create and Join opened the expected screens.
  The Secret key toast initially clipped at 320 px. After adjusting its spacing and type,
  the full message fit at 320, 390 and 1260 px without covering Back.
- Verified “Service unavailable” in the gallery. All 13 UI tests passed. The gallery run
  failed only on the same 24 image differences.
- Tested a click during Mac Welcome and taps during both iPhone endings. Each greeting
  continued before showing the expected destination. The Mac Escape test passed. Lint,
  117 non-UI tests, 13 UI tests and the gallery check passed. The full command failed
  only on the existing four Welcome and 20 Join screenshot differences.
- Verified Agent and its desktop service on the MacBook and Agent on Agent Manual.
  Xcode reported the iPhone 18 Pro unavailable (CoreDevice error 4016). Verified the
  signed package and private Tailscale install route. Physical installation is unconfirmed.
- Verified the renamed shader against the source in both installed bundles. The installer
  verified the MacBook app and `desktop_service` and the Agent Manual app. The motion test passed.
- After the rename, 116 non-UI tests and 11 UI tests passed. All four Welcome captures
  matched their pre-rename files byte for byte. `tests/run.sh` failed on the same 24
  differences from approved references (four Welcome and 20 Join). The gallery check
  passed with all 38 captures. Left the references unchanged.
- Motion tests cover fast replies and both endings after eight seconds of waiting.
  Lint passed. With a temporary 5.2-second delay on the test service, the Mac and iPhone
  workspace tests passed. Checked the [recordings][delay] and removed the delay.
- Verified Agent and its desktop helper on MacBook, Agent Manual, and the signed app on
  Noah's iPhone 18 Pro. Its running executable matched the receipt. The bundled shader
  matched its source byte for byte on all three targets.
- The full run after the reorganization passed 116 non-UI tests and 11 UI tests.
  It exited 1 on the same 24 Welcome and Join comparisons as the Dec 14 23:50 run.
  Every changed pixel count matched. Gallery freshness passed. No references changed.
- Matched four Mac launches to the old `dist/Agent.app` by executable UUID in the system log.
  Ran `python3 packaging/apple/install_review_apps.py` without the debug flag. It verified
  the standard MacBook app, its desktop service and Agent Manual. The installed Mac executable
  and assets matched the native build byte for byte. Both cold launches in
  `tests/run.sh mac workspace` passed in the VM and both workspace captures matched.
- After consolidating Mac builds, Launch Services still listed six old scratch apps.
  Unregistered them without removing their files. Confirmed that macOS now resolves
  `com.iamnoah.agent` only to `dist/Agent.app`. The Mac app and helper ran from that bundle.
- Compared the [two endings][endings] at the nod. The GPU test verifies identical pixels
  just before and at the nod, then checks the depth of the tile and face. Tested the shared
  ripple at 100 times on three screen sizes. The offline Metal preview initially stopped
  when FFmpeg closed the pipe early. Matched the frame count and verified the final sequence.
- The first gallery and final full run with XCTest video retention both exited 1 on the same
  24 existing image differences. Each pixel count matched the 21:35 run. All 11 UI tests,
  116 non-UI tests, lint and gallery freshness passed. Kept the references unchanged.
- Verified the ripple build on MacBook, including `desktop_service`, and Agent Manual.
  Installed and launched the signed build on Noah's iPhone 18 Pro. The running executable
  and installed app matched the receipt. Reviewed the recordings from the VM and simulator.
- The first sandbox runs could not write the Swift cache or check WindowServer. Retried with
  host access. The focused runner rejected `workspace_role_none` as a scenario. Used `workspace`
  to cover both roles. The first Mac test found the workspace row behind the splash despite
  `accessibilityHidden`. Ignoring its children until the reveal ends fixed both cases.
- The focused Mac and iPhone workspace tests passed, including resume on iPhone.
  Reviewed the [Mac and iPhone workspace reveal][reveal] and [full iPhone launch][launch].
  The Metal test checks both flight paths with and without a workspace. Lint passed.
- All 11 UI tests and the non-UI tests passed. `tests/run.sh` exited 1 at image comparison.
  All six workspace and eight secret key images matched. The same four Welcome and 20 Join
  images differed by the same pixel counts as the 18:31 run. Kept the references unchanged.
  The gallery freshness check passed.
- `python3 packaging/apple/install_review_apps.py --debug-tools` verified Agent and its desktop
  service on the MacBook and Agent on Agent Manual. Installed the signed workspace reveal
  build on Noah’s iPhone 18 Pro and launched it. Xcode rejected the URL filter and the
  process ID changed between checks. The installed app, launch receipt and running executable
  all matched the new installation path. Verified the animation visually on the simulator.
- Rebuilt both timings and decoded the 60 fps films. Checked the title, trails, pearl spacing,
  chime, and transition to touch. The opening and resting frames match Take 8.
- Verified the four original study files in scratch match their originals byte for byte.
- The first gallery run caught a click on a hidden control. Both focused Welcome tests passed
  after the fix. The resting and service error captures matched all four existing references.
- The iPhone Join test passed after delaying audio setup until the first tap.
- The first Mac Escape test failed because no view had focus.
  The check passed after giving the greeting focus until the workspace choices appear.
- Enabled Reduce Motion in Settings on a disposable iPhone. The app went straight to the
  workspace actions. The test passed without changing settings on either review device.
- `cargo test --test apple_unit_tests welcome_motion -- --exact` passed. It checks the orbit,
  collision, wave, nod, lift, ripples, repeated touches, and Metal overlay at rest.
- Compared all 40,320 chime samples with the study. The largest difference was below 0.00000002.
- `tests/lint/run.sh` and `git diff --check` passed. Decoded both live recordings and the
  [side-by-side preview](../.scratch/2026-12-14-01-09-welcome-motion/native/first-hello.mp4).
  The test videos were silent. The preview uses the samples generated by the app.
- The first `tests/run.sh 4` stopped on pass two. Welcome matched on both runs. The iPhone
  Join sheet differed in `invite_partial`, `unavailable`, and `invite`. Kept the original
  references and comparison rules. The next batch stopped on pass three with 828 changed
  pixels on the [known sheet edge](2026-12-10-20-20-sheet-consistency.md).
- After the button fix, `tests/run.sh 4` passed all four runs in 353 seconds. All 152 screen
  comparisons matched. No button presses needed retries. The screen gallery is current.
- The installer verified Agent and `desktop_service` on the MacBook and Agent on Agent Manual.
  Both opened their existing workspaces. Tested Welcome from a clean launch in the Mac VM
  and iPhone simulator.
- `python3 packaging/apple/build_app.py iphone` and the signature check passed. Noah confirmed
  the first [remote install](2026-12-14-13-22-iphone-install.md) on his iPhone.
- Verified a [cold launch](../.scratch/2026-12-14-12-32-debug-overlay/cold-launch.mp4)
  with a workspace on the iPhone simulator. The pearls crossed the left, top, and right edges.
  Resuming kept the workspace open. Terminating and opening the app replayed the greeting.
  The Mac VM also opened its workspace after the greeting. All 38 gallery captures matched.
- Verified installation on the MacBook and Agent Manual. Both showed the workspace buttons
  with the service unreachable. The [iPhone recording](../.scratch/2026-12-14-13-22-iphone-install/offline-welcome.mp4)
  shows the drag, tap, and delayed error. The original iPhone check expected a single
  window even while the error message had its own window. Updated that assertion.
- The saved VM failed to resume twice. Ran the suite in a fresh clone of the Xcode template.
  The Mac and iPhone Welcome tests passed, including recovery on the next press. The gallery
  check passed. The comparison command failed only for the two updated error states. All
  other 36 captures matched. Kept the original references for review.
- Google sign-in in Chrome authorized the mini's Tailscale SSH session. The mini was at
  the login window with the login keychain locked. The installed service was stopped.
  Its signature and launch configuration were valid. A direct start failed with
  “Could not save device identity in Keychain”. After Noah signed in as joah, the service
  and workspace lookup recovered.
- The Metal test compared every pixel of the tile and shadow as buttons finished, at rest,
  at first contact and after release. All matched. It also verified that tapping changes the
  pose and that the native button areas are clear. Lint passed.
- Verified the debug build on MacBook and Agent Manual. Signed the iPhone build and made it
  available over Tailscale. The saved VM could not restore its snapshot (permission denied).
- Retested in a fresh VM. All 11 UI tests passed. The [Welcome recording][welcome-film]
  shows the same icon through the drag and tap. The [Join recording][join-film] confirms
  that the tile stays fixed as the keyboard closes. Reverified both review installs.
- The gallery check passed. The comparison failed on four Welcome and 20 Join captures.
  These show the updated icon, including behind sheets, and the earlier error changes.
  All 14 other captures matched. Kept the original references.
- Installed the signed debug build directly on Noah's iPhone 18 Pro over Wi-Fi. The installed
  app path matched the install receipt. iOS blocked launch while locked. Rechecked the running
  MacBook app, desktop helper and Agent Manual against the verified builds.
- Compared the 10,368-byte study with the 10,824-byte app SVG and Metal frame in browser
  previews at 36 and 60 points. Checked dark, light and narrow layouts and keyboard switching.
  The study has not gone through the system icon mask on either device.

## Follow-ups

- Ask Noah to approve the orbit during a slow workspace check.
- Ask Noah to approve the shared ripple and workspace reveal on Mac and iPhone.

[delay]: ../.scratch/2026-12-15-01-36-welcome-orbit/slow-lookup.mp4
[endings]: ../.scratch/2026-12-14-23-44-welcome-ripple/two-endings.mp4
[reveal]: ../.scratch/2026-12-14-23-44-welcome-ripple/workspace-reveal.mp4
[launch]: ../.scratch/2026-12-14-23-44-welcome-ripple/iphone-launch.mp4
[welcome-film]: ../.scratch/2026-12-14-18-23-welcome-porcelain/welcome.mp4
[join-film]: ../.scratch/2026-12-14-18-23-welcome-porcelain/keyboard.mp4
[study]: ../.scratch/2026-12-14-18-23-welcome-porcelain/polished.html
[polished]: ../.scratch/2026-12-14-18-23-welcome-porcelain/polished.svg
