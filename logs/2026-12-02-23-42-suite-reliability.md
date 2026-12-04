# Isolate and speed up the full test suite

## Context

Noah's desktop lost keyboard focus during Mac UI tests. Repeated runs also produced different
gallery images for the same app state. The daily command must run the full workspace suite under
the standard local account `tests`, with Noah still using his own desktop.

## Decisions

- Use the off-console graphical login of `tests` (UID 502). A second Space or monitor on Noah's
  desktop shares keyboard focus. Confirm the login before launching UI and stop the batch if
  the tests desktop becomes active.
- Keep Cargo's normal parallelism. Count four consecutive full runs on the same source, signed
  bundles and references. Every failure stops the batch. Keep its first result and diagnostics.
- Compare the full 2000 × 1480 Mac window and the full 1170 × 2532 iPhone display. Keep existing
  per-channel tolerances. Use separate recorded references for verified OS appearances.

## Changes

- `tests/ui/worker/run.sh` prepares signed apps in parallel, prints live progress and paths,
  and returns the batch's exit status. The Terminal worker stages the source and signed bundles
  once per batch in the tests user's cache. Subsequent batches use the same worker. Standard
  Terminal Accessibility and Screen Recording grants apply in that login.
- Give each iPhone test a disposable clone of a clean, initialized iPhone 17e. Boot the template
  once per runtime. Install the signed production app and use a separate service and app home
  for each simulator. Group XCTest methods to reduce repeated harness launches.
- Wait for the full typed draft in the iPhone Send and gallery tests. Send still checks the
  button state and requires the service to receive exactly one complete message.
- Wait for settled iPhone frames and verify their dimensions. For the system home indicator,
  match the entire recorded indicator over its corresponding background. Compare both complete
  native layouts of the redacted generated key. Keep the rest of the screen under comparison.
- Set the iPhone workspace sheet height and drag handle from confirmed membership. Use
  Accessibility to expand manual pairing on Mac. Focus Cancel explicitly. Select the Mac
  confirmation reference from the window's activation state and captured color space.

## Verification

| Failure observed | Evidence and correction |
| --- | --- |
| iPhone denied drag handle | 507 or 1,595 changed pixels. A fast response could leave the loading sheet's compact height in effect. Restrict compact presentation to confirmed existing links. The single-height denied sheet has no grabber. |
| iPhone composer caret and home indicator | A blinking caret prevented stable captures or left a partial caret (413 pixels). Use the nonblinking cursor on the disposable simulator. SpringBoard's home indicator appeared intermittently on workspace, linked devices, Markdown, composer, onboarding and startup. App-only screenshots still included it. Replayed five saved examples and verified a one-pixel red defect inside the indicator still fails. |
| Generated secret key | A random key could wrap to one extra line and move the confirmation button. Verified both complete layouts. Fixed the coverage check counting the alternate-reference directory as another capture. |
| Mac sign-out and revoke | Cancel can have keyboard focus in an inactive window. Active/background dialogs differed by 797,073 to 860,720 pixels. Verify confirmation text in the captured image and select the reference for the actual activation state. |
| Mac manual pairing | 5,910 pixels differed. A global mouse click activated the name field. “Studio” became “Studi” and Save was enabled. Verified the expanded form after changing to an Accessibility press. |
| Mac JSON and toolbar | Empty events repeatedly differed at the same 64 title-bar pixels. Both JSON windows showed the same current title bar. Updated that reference. Tool result and approved each varied by five levels at (577, 64) on the foreground desktop. Rejected raising tolerance across the toolbar. |
| Off-console sign-out | First the driver lacked Accessibility, then screencapture could not create an image. Granting both permissions to Terminal in the tests login enabled capture. All three regions of the resulting 4,000-pixel diff had the expected content. The display was sRGB instead of Display P3. The red channel inside the blue ring measured 26 versus 36 after conversion. |
| Other Mac color differences | The first isolated Mac gallery passed 21/34. Reviewed permissions (900 pixels), conversation saved/search (84 each), error (21,350), screenshot (3), tool result (7), revoke (15,689), first launch (235), admin review (584), denied/invite (1,113 each), replace key (1,297), and save key (1,002). All expected geometry and controls were present. Replayed all 34 against the reviewed display-specific references. |
| Simulator build | Reproduced Cargo exit 101 and the same mid-warning “Resource temporarily unavailable (os error 35)” using a slow nonblocking diagnostics pipe. The identical build with regular-file output exited 0. The daily command redirects each build to its own regular file. The original command did not record its descriptor flags, and the kernel recorded no process-limit errors in the incident window. |
| Worker completion and diagnostics | An early launcher lacked permission to rename its status file. The daily runner now receives the exit status. The original XCTest attachment filter exported an empty manifest. Preserve complete failed result bundles and gallery artifacts. Verified the worker accepted another job after failure. |
| Send and chat setup | Send initially read “hell” after typing “hello test”. The complete-value assertion and service check passed on the next run. Another run missed all three ChatGPT captures. Its recording showed the native user question while setup awaited the rendered reply. Wait for the question during setup. Still require the reply in the saved-chat test. |
| iPhone revoke and draft references | Two independent full revoke images matched exactly. All 260 changed pixels were on the same access arrow and the confirmation was present. Three draft images matched exactly, including the correct text, enabled Send, and the keyboard suggestions (“h”, “hey”, “how”). Changing the Predictive Text preference had no effect. Reopening the draft triggered the iOS typing tutorial and edit menu. Rejected that capture, restored direct typing, and used the reviewed reference. |
| Mac resize experiment | Two matching frames could be sampled too soon. Saved JSON, permissions, first launch and startup error reported the requested Accessibility frame before WindowServer exposed it. Empty events returned a wrong-sized bitmap. Restored the resize delay. All 34 Mac images passed in the next run. |
| iPhone setup notification | A warm parallel run differed at 259,848 pixels in the composer. The full image showed the system “Ready for Apple Intelligence” banner over the navigation bar. Verified Vision recognizes the exact title in the failed capture and only “Example chat” in the reference. Wait for the banner to leave before saving. |

The raw executable pilot never became key. A signed bundle launched through Launch Services
became frontmost and key in the tests desktop (PID 17242) while only iTerm2 had focus on Noah's.
The real sign-out pilot also left the physical desktop with iTerm2 or Codex. A direct UI
invocation on Noah's login refused to create a simulator.

The early foreground runs failed at 226.49, 217.87, 218.05, 214.30, 212.65 and 211.53 seconds.
They reproduced the capture failures above. A later foreground pass took 214.38 seconds in the
library. Stopped the following run when Noah reported focus theft. Foreground runs do not count.

| Isolated run | Time and outcome |
| --- | --- |
| Mac gallery only | 125.65 s for 34 captures. App processes took 124.38 s combined, median 3.74 s. The Mac desktop lock protects real window and focus operations while the simulators run. |
| First full attempts | 616.0 and 571.4 s inside Cargo. The library stopped after 599.40 s (Send and gallery) and 571.28 s (gallery). Another gallery failure stopped the library at 515.85 s. |
| One grouped gallery, fresh devices | 547 s. All 11 gallery XCTest methods ran. The reopened composer showed the typing tutorial. Fresh simulator boots took 70 and 111 s. |
| First clean simulator template | 527.6 s inside Cargo. All 138 tests passed, including 134 library tests in 522.90 s. Included the template's first initialization. The cached app checks overlapped and took 0.8 s on Mac and 0.6 s on simulator. |
| Warm template, serial simulators | 494 s from invocation to exit. All iPhone tests passed. Five Mac resize failures. |
| Warm template, parallel simulators | 423 s from invocation to exit. All Mac tests passed. One iPhone setup notification. The library took 418.88 s, compared with 488.60 s in the serial experiment. |

The two-group gallery benchmark completed in 373 s including setup. All 139 Rust tests passed.
Swift ran the same eleven gallery methods plus the independent Send test. The extra Rust test
separates workspace and conversation galleries. The batch export check exercised success and
failure exit codes (0 and 101) and resolved all 67 current and reference image links plus the
changed image's diff from a real failing report.

In the first four-run batch, the first two runs passed in 366 and 375 s. The third failed on
Mac save key (362.89 s in the library). The actual three-line redaction was 96 pixels tall. The
two-line sRGB baseline was 64 pixels tall and differed by 44,725 pixels. The existing three-line
Display P3 layout had identical geometry and differed by 1,002 color pixels. Reviewed the full
capture and added the three-line sRGB reference. Replayed it against all three references: only
the new one passed. Changing one pixel at (1200, 700) produced exactly one changed pixel and
a failing comparison against that reference. Both platforms now measure the rendered key's height in body-text lines and
select that exact reference before comparison. The gallery displays the selected reference.

Measured signed build preparation in two fresh scratch copies with the same offline dependency
cache and installed resvg tool. Both rebuilt Mac and simulator apps from empty Cargo, Swift,
asset and bundle outputs. The sequential build took 50.82 s. The parallel build took 36.29 s
(29% faster). Immediate unchanged checks reused both signed bundles in 0.95 and 0.59 s,
respectively. This measures the packaging phase independently of the test session.

The next batch stopped at its first run (134/135 library tests passed in 362.38 s).
The exported Send recording showed the Apple Intelligence notification landing over the toolbar
and opening Settings when XCTest tapped it. The empty-state New conversation button remained
visible throughout. It now has a stable accessibility identifier and the test taps that button
once. The new-chat, Send and service assertions still follow the same creation action. Two
simultaneous gallery result bundles had the same time-based filename. The worker now preserves
the suite directory when exporting each bundle.

**Four consecutive passes**

Batch `.build/test-session/run.AbTioe` ran `cargo test --workspace` four times in the
off-console login of `tests`. Wall times were 366, 367, 368 and 371 seconds. The whole command
took 1,490 seconds including builds and setup. Each run passed 139 Rust tests with zero ignored
or filtered tests and no retries. Each also passed all 12 iPhone XCTest methods, including Send,
and compared 34 full Mac windows and 33 full iPhone screens.

The source and reference hash matched before and after the batch, as did both verified app
signatures. The physical console belonged to `noah`. Its activation monitor recorded Codex
in front before the first run and no application switches throughout the batch.

The warm single-run benchmark fell from 494 seconds with serial simulators to 423 seconds
with parallel simulators, then to 373 seconds with two gallery groups. The first two experiments
reported snapshot failures as recorded above. The last passed. Real iPhone UI interactions
still determine the finish time. In the second verification run the two gallery groups spent
230 and 270 seconds in XCTest, in parallel.

Daily command: `tests/ui/worker/run.sh`. The running worker accepted new batches after
failures without asking for another password. It was already running when the report export
and interrupted-simulator cleanup changed. Those worker changes take effect on its next start.
The revised gallery export was checked separately with both success and failure exit codes.

Removed the completed TODOs for desktop focus, suite reliability, and the compact iPhone invite.
The invite test opens a workspace link, captures the full screen, then taps Request access.
The Settings-menu TODO still calls for checking a missed tap immediately after a workspace switch.
Documented the account setup and worker lifetime in the root README.

The worker and its session check now live together in `tests/ui/worker/` as `worker.sh`
and `require_background_desktop.swift`. Updated both the suite launcher and the Rust test setup.

## Follow-ups

- Run the same single iPhone gallery flow under `tests` and `noah`. Use the same signed app,
  simulator runtime, and warm build caches. Time each run from simulator setup through cleanup.
  During the `noah` run, record foreground app changes to see whether Simulator or XCTest takes
  focus. Use the results to decide whether to run iPhone tests under the usual login while
  keeping Mac UI tests on the separate `tests` desktop.
