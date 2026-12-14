# xctest-suite-performance

## Context

The previous full run took 90.11 s. Aim for 9 s with fresh services, native input, all
38 approved images, gallery publication, review apps and cleanup. Time the ordinary
`tests/run.sh` from invocation to exit. Keep the 350 ms desktop guard. After the user stopped
the performance trials, they requested one shared VM and a simpler runner.

In the previous run, Mac, iPhone and local tests overlapped. They took 86, 83 and
40 s. The table gives the earlier XCTest times before this investigation.

| Earlier run | Xcode | Test body | Captures within body |
| --- | ---: | ---: | ---: |
| Mac Join | 28.43 s | 25.44 s | 7.67 s |
| Mac Secret key | 22.08 s | 19.98 s | 2.90 s |
| iPhone Join | 47.38 s | 42.41 s | 7.39 s |
| iPhone Secret key | 27.83 s | 25.41 s | 2.20 s |

## Decisions

- Keep XCTest. The Mac test waits 3 s for confirmation, 3.4 s for Copy feedback and
  4 s for the toast to disappear. These sequential app delays alone take 10.4 s.
  The measured steps including input and polling took 13.04–13.93 s at baseline.
  Overlapping Copy saved about 3 s but could hide a bug where Copy starts the
  confirmation timer. Opus 5.5 also identified this gap.
- Keep all native gestures and real timers. The baseline iPhone Join test spent
  10.32–10.46 s just sending 20 taps, five typing actions and a drag before idle waits.
  Skipping XCTest animation waits through an unsupported API failed in 88.02 and
  86.44 s. The invite field lost focus and the key remained visible after creation.
- Use one suspended VM with two clean, booted simulator clones for every UI command.
  After reviewing the file count, the user chose one preparation command and a shared
  Apple build script. Drop the host simulator fallback and the Mac-only path. Accept
  about 7 s more startup for focused Mac runs. Keep the original images untouched.
- Keep separate methods, services and failure reports. Batching two iPhone roles cut
  Xcode from 7.62 + 6.05 to 11.42 s, but the command went from 30.15 to 29.69 s
  including a rebuild. A four-case batch saved 8.04 s in Xcode but took 78.27 s
  overall vs 76.44 s with separate calls. Two Mac sessions saved 2.36 s at the cost
  of a launch protocol and test ordering constraints.
- The old driver used accessibility actions and posted text.
  It took 41.49 s inside the VM for all 19 images vs
  57.06 s for one XCTest session. Its historical 37.81 s run omitted Workspace.
- Keep immediate clipboard verification. The contents changed before a delayed check.
  Reading inside iPhone XCTest prompted for permission. No permission was granted.

## Changes

- [VM setup](../docs/tests/tests.md#prepare-the-test-vm) uses `tests/run.sh prepare`.
  It imports a verified iOS runtime, lists XCTest cases, removes the iPhone runners
  and suspends the VM. Every UI mode requires the same snapshot. Check Xcode and the
  selected devices before running. Bound each VM probe to 2 s within 180 s.
- Put VM management under `tests/ui/vm/`. Let `tests/ui/vm/host_build_tests.sh` build
  both XCTest bundles and one comparator. The Rust runner consumes those products.
  Remove the host simulator lifecycle and the second Mac setup path. One VM deletion
  removes both phones, their services and all app data. The consolidation removed
  five files and 331 lines net under `src/` and `tests/`, counting moves once.
- Pair `host_vm_prepare.sh` with `vm_prepare.sh`. Only `tests/run.sh prepare`
  uses them. Keep the host recovery test beside its script and group the short Mac
  press with the other shared `XCUIElement` methods.
- Use `host` and `vm` consistently in the runner. Keep the exact simulator name prefix
  from the suspended snapshot in `device.json` for both creation and validation.
  Keep the naming changes separate for review.
- Keep `tests/core/monitor_host.py` with the suite infrastructure and `vm_app_paths.rs`
  beside the VM scripts. Test that the gallery detects changes to the moved files.
  Document which Mac runs each script. Name the app builder `build_app.py`.
- Put the combined failure test in `core/runner/runner_test.rs` beside the runner.
  Use the same scenario lookup as focused runs. Keep the test-only `TempDir` move
  separate from the device tests that use it.
- Build the Apple targets during restore. Compile each Swift module in one invocation.
  Build assets and the desktop helper concurrently. Parallelize review builds, then
  verify both installations. Keep input and signature checks. Reuse TypeScript build
  information while running the viewer checks on every publication.
- Overlap Mac positioning with XCTest startup and verify the entire frame. Start with
  Secret key. Use native 20 ms Mac presses. Measure each capture. Start Mac capture
  immediately and check iPhone setup notices during the stability interval. Keep two
  identical frames at least 200 ms apart on Mac and 250 ms on iPhone.
- Observe the iPhone background transition before Home, then wait for suspension.
  Verify keyboard dismissal. Wait for the old toast window to leave. Require the
  new toast to disappear after the swipe within 4 s of starting the retry.
- Give each scenario separate storage. Keep later cases running after a failed role
  or clipboard check. Clean test device files on thread exit, avoiding 49 leftover
  directories per run. Remove temporary service timers. Most calls took under 1 ms.
  The longest was 64.51 ms. Setup took 16–78 ms.

## Verification

- After the VM rename, the suite passed in 83 s on the existing snapshot. All 38
  images matched. Both review apps, gallery freshness, formatting, Clippy and lint
  passed. The peak host query took 4.5 ms. No disposable VM remained.
- After grouping the VM files, the suite reported 84 s and a 5.1 ms peak host query.
  All 38 images matched. Both review apps, gallery freshness, formatting, Clippy and
  lint passed. No disposable VM remained. Checked the renamed host preparation script
  in a temporary folder without rebuilding the snapshot.
- After the Rust file moves, the sandbox denied the focused test's localhost bind.
  It passed with local networking and again in the full suite. The suite reported 83 s,
  38 matches, both review apps verified and a 5.2 ms peak query. Gallery freshness,
  formatting, Clippy and lint passed. No disposable VM remained.
- Across six combined runs (18:34 × 4, 19:05 and 19:42), median Xcode times for
  Join vs the other scenarios combined were 23.4 vs 34.2 s on Mac and 47.7 vs 50.9 s
  on iPhone. The two phone groups overlapped. The earlier 103.22 s single-phone trial
  ran on the host, so it cannot measure the cost of using one phone inside the VM.
- After the script renames, `tests/run.sh` reported 84 s. One clone ran both galleries.
  All 38 images matched. Both review apps, gallery freshness, formatting, Clippy and lint
  passed. The peak completed host query took 5.3 ms. Tart showed no working clone.
  Checked shell syntax for preparation and kept the existing snapshot.
- Both XCTest targets built the shared `short_click()` method without a platform
  condition. Only Mac calls it. Ran `host_test.sh` from the repository root and
  beside `host.sh`. Verified `host_vm_prepare.sh` copied the runtime, device
  configuration and `vm_prepare.sh` to a temporary directory. Kept the snapshot.
  The full suite passed in 82.05 s with 38 matches and both review apps verified.
  Gallery freshness, all reference hashes, formatting, Clippy and lint passed.
- After consolidation, `tests/run.sh non-ui` passed 110 Rust tests, including coverage
  for VM ownership, unavailable snapshots, simulator identity and fresh gallery inputs.
  Formatting, Clippy and five lint tests passed.
- Verified `prepare` with an isolated snapshot name. Setup took 229.73 s. The gallery
  command using that image took 74.61 s and matched all 38 references. Removed the
  test image. The normal command refused to overwrite `agent-gallery-ready` as expected.
- On the existing combined image, `tests/run.sh mac join_workspace` took 41.05 s
  and `tests/run.sh iphone secret_key` took 42.12 s. All ten and five captures matched.
  The published report and index hashes stayed unchanged.
- After cleanup, `tests/run.sh` passed in 79.61 s. The VM group took 77 s including
  startup and shutdown. Inside it Mac took 60 s and iPhone took 54 s. Local tests took
  21 s in parallel. CPU averaged 29.9% and peaked at 47.67%. The slowest completed
  desktop query took 4.7 ms. This single run does not establish a new median.
- `tests/run.sh 4` passed in 306.81 s, including one publication and one review install.
  Each of the four fresh VMs ran 11 XCTest methods and matched all 38 images. All
  110 local Rust tests passed in every round. CPU averaged 30.1%, with no samples
  over 90%, normal memory pressure and no swap growth. The peak query took 5.2 ms.
  Both commands verified MacBook and Agent Manual. The gallery freshness check and all
  38 reference hashes passed. No disposable VM or simulator remained. The earlier
  network failure did not recur. See the [cleanup diff][cleanup] and [audit][audit].

Before removing the fallback, the warm median fell from **96.47 to 83.39 s**.
That saves 13.08 s per successful run, or 13.6% (1.16×). The 9 s goal remains out of
reach with the current contract.
These are sequential `tests/run.sh` invocations from start through exit, including
review installs and cleanup. Compare three baseline passes with two warm passes on the combined image.
The first final run after rebuilding passed in 89.62 s. It is separate.

| Measurement | Baseline | Combined VM before cleanup |
| --- | ---: | ---: |
| Warm passes in order (s) | 96.47, 94.85, 100.44 | 83.38, 83.40 |
| Warm passes / attempts | 3 / 9 | 2 / 4 |
| Runner build | 0–1 s | under 1 s |
| VM ready | 8 s | 15.5 s |
| Longer UI group including VM startup and cleanup | 92 s | 80.5 s |
| Mac inside VM | 80.93 s | 63.42 s |
| iPhone including device setup | 85.24 s | 59.61 s |
| Local non-UI group | 18 s | 12.5 s |
| Publish / verify apps | 1 / 3 s | 0.5 / 1.5 s |
| Average system CPU | 66.4% | 37.95% |
| Highest observed system CPU | 100% | 57.51% |
| Estimated time above 90% CPU | 20.12 s | 0 s |
| Slowest completed window query per run, median | 231 ms | 11.15 ms |
| Worst completed query across passes | 284.5 ms | 11.7 ms |
| Peak wired memory growth | 3.8 GiB | 3.0 GiB |
| Pressure / swap growth | Normal / 0 | Normal / 0 |
| Peak drop in free disk space during a run | 1.12 GiB | 0.56 GiB |

The groups overlap. Shell counters round to whole seconds. Times are medians unless
marked otherwise. The baseline started host simulators while the Mac VM resumed.
The new VM took longer to resume but contained both simulators. Their readiness
checks took 1.09–1.39 s vs 12.66–15.61 s to start each host clone. Mac finished last.
Even eliminating the entire 15.5 s restore would leave about 68 s at these timings.

Host CPU samples came from one-second Mach counter changes. Estimated system CPU time
fell from 1,124 to 567 core-seconds. Among sampled processes, wallpaper and widgets
fell from 107 to under 1, diagnosticd from 73 to under 1 and fseventsd from 41 to
under 1. Virtualization rose from 121 to 283 and WindowServer from 51 to 54.
The VM contributes to virtualization totals. Short processes can escape sampling.
A window list query measures only one aspect of desktop responsiveness.

| XCTest measurements | Baseline | Combined VM before cleanup |
| --- | ---: | ---: |
| Mac Xcode time outside cases | 15.81 s | 12.43 s |
| Mac case bodies | 57.16 s | 49.27 s |
| Mac Join / Secret key | 29.18 / 21.29 s | 21.63 / 24.80 s |
| Mac captures / comparisons | 14.93 / 1.14 s | 11.28 / 1.22 s |
| iPhone Join / Secret key | 43.53 / 25.98 s | 46.57 / 23.61 s |
| iPhone captures / comparisons across two workers | 12.74 / 1.83 s | 12.90 / 1.35 s |

The first Mac case now includes more startup work. Xcode and positioning overlap.
The three Mac Secret key timer intervals including gestures and polling still took
12.51–12.73 s. The iPhone Join input intervals still took 10.40–10.45 s before
idle waits. Capture times are already in the test bodies.

- The last two attempts before cleanup failed in 14.73 and 14.34 s. Tart reported
  `Failed to create a vmnet network for host-only networking: general failure`.
  Local tests passed. Neither UI group started. Both commands failed and removed
  the clone. No new gallery or review app was published. Stopped after one retry.
  Do not infer a reliable pass rate from this small final sample.
- Original snapshot preparation took 272.83 s.
  Free disk space fell by about 19.25 GiB. This includes other host activity, with
  lint at the start. A running VM gets eight CPU cores and 16 GiB. The suspended
  image runs no workers. Keep this one-time cost separate from each complete run.
- Audited every final pass against the first baseline pass. All six Mac methods, five
  iPhone methods, 19 comparisons per platform and 104 original local Rust tests ran.
  Six more Rust tests passed, along with five service and two viewer checks. Both
  the MacBook and Agent Manual installations verified each time.
- Checked the published gallery with `python3 tests/ui/screen_gallery/gallery.py check`.
  All 38 reference hashes, the pixel comparator and the desktop guard match the
  originals. With copied reports, publication rejected mismatched builds, stale data,
  duplicates and an invalid path. Readers saw only the old or the new index. Removing
  one platform reported all 19 missing captures.
- `tests/lint/run.sh` passed formatting, Clippy with warnings denied and five lint tests.
  Shell syntax checks and `git diff --check` passed. Removed experimental VMs
  and caches. The original templates remain. No disposable VM or simulator
  remains. Agent Manual remains available for review.
- The initial repeat series used the new image. Timings for cold builds, source
  changes and the host fallback below came from earlier development trials.
- The baseline passed three of nine attempts. Six failures took 94.26 s (swipe),
  93.00 s (background observation) and 89.05, 90.87, 96.43 and 98.84 s (sheet).
  Each sheet failure changed the same 824 pixels in row 1768. Negative controls
  without a swipe failed, including one allowed to expire automatically at 5.29 s.
- Baseline Swift, Mac Rust and gallery test edits took 117.34, 120.08 and 97.40 s.
  Restoring Swift hit the guard. Cold project caches took 179.67 s with a sheet
  failure and 187.45 s with a pass. A revised parallel prototype took 87.07 s after
  a Swift edit and 91.31 s after Rust. A cold two-directory build took 134.09 vs
  146.31 s. Warm runs took 84.03 vs 83.94 s. Dropped the extra 707 MiB cache.
- Building Swift as a module cut the Mac step from 4.58 to 1.55 s and simulator
  from 3.86 to 1.42 s. Four alternating review checks per configuration gave
  medians of 2.93 s serial vs 1.92 s parallel. Incremental viewer builds took
  0.80 vs 1.05 s. They caught a type error and reproduced identical outputs.
- Mac Join clicks took 5.08 vs 7.27 s. Focused Mac Join took 36.85 vs 45.45 s
  in a pair of trials. Shorter iPhone presses gave 41.57 vs
  41.26–41.53 s in Join. Kept iPhone taps. Reading PNG data took under 1 ms per
  platform. Batching Mac comparisons saved 0.22 s. Two workers saved 0.53 s.
  Neither justified extra code.
  The banner check during settling cut iPhone captures from 13.27–13.82 to 12.26–12.93 s.
- Local tests took 8.17, 5.82 and 5.05 s at one, two and four threads. Workspace
  isolation took 2.18 s including 0.96 s for Keychain writes. A 65 MiB transfer took
  1.10 s. Under host load one 39 s group spent 20.50 s in tests. Node once took
  23.83 s for under 1 s of checks. A competing cold Cargo build finished at 61 s
  after reporting a directory lock wait.
- Host scheduling, delaying local work by 30 s and raising priority took 94.33, 94.86
  and 99.37 s with 22, 28 and 30 high CPU samples. Seven host trials hit the guard.
  Warming a simulator for 35 s saved 0.23 s. A 180 s warmup still hit 100% CPU.
  One phone took 103.22 s. Concurrent Mac VMs took 84.90–89.32 s with phones.
  Two 14 GiB VMs gave pressure warnings for 62 of 94 samples. Stopped that trial series.
- Six successful warm trials with ordinary or lower iPhone priority in the VM
  took 81.94–82.99 s. Each passed all image and review checks. Kept ordinary priority.
  Six short-probe runs reached the VM in 13–14 s vs a previous median of 17.13 s.
- Local artifacts include the [run index][runs], [timings][times], [CPU plot][cpu],
  [experiments][study] and [timeline][timeline]. The 489 measured commands took 9 h 40 min
  across 15 h 33 min. The elapsed time includes a DNS outage. No benchmark ran between
  05:53:35 and 11:22:23 Pacific.

[cleanup]: ../.scratch/2026-12-13-02-17-suite-performance/single-vm/cleanup.patch
[audit]: ../.scratch/2026-12-13-02-17-suite-performance/single-vm/audit.log
[runs]: ../.scratch/2026-12-13-02-17-suite-performance/measurements.tsv
[times]: ../.scratch/2026-12-13-02-17-suite-performance/component-timings.txt
[cpu]: ../.scratch/2026-12-13-02-17-suite-performance/host-cpu.svg
[study]: ../.scratch/2026-12-13-02-17-suite-performance/study.md
[timeline]: ../.scratch/2026-12-13-02-17-suite-performance/timeline.md

## Follow-ups

- Build `agent-gallery-ready` directly from a clone of `macos-tahoe-base` during
  `tests/run.sh prepare`. Measure the cost of reinstalling Xcode on each refresh
  before dropping the dependency on `agent-mac-xctest`.
- Compare one and two iPhone workers in the same combined VM. If parallelism pays off,
  balance scenarios by duration in the iPhone runner. Keep Mac execution serial because
  the tests share keyboard focus. Focused runs need only one worker.
- Check why host-only networking sometimes fails before Tart resumes the VM.
  This also happened in four earlier trials. It recovered without a host change that
  time. A different network attachment could not restore existing images.
- On other experimental images, Join sometimes differed along the sheet edge or by a
  0.2% scale change. Identical accessibility bounds did not guarantee matching pixels.
  XCTest also stalled after Home. A diagnostic run took 751.30 s with eleven 60 s
  animation waits. Main-loop replies continued. Unmatched animation warnings also
  occurred on passing runs. Preserve the comparisons and investigate presentation timing.
- Three experimental Mac Join cases differed on 1–3 pixels at x 0, y 37–39.
  A Tool capture differed on six pixels at x 0, y 37–42. No tolerance changed.
  Verify ordinary desktop use separately from the WindowServer query proxy.
- Getting below 9 s requires a different contract for time or gestures. Review that
  choice before pursuing a separate fast check. Keep full native coverage.
