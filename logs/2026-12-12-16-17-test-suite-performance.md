# test-suite-performance

## Context

The last sequential XCTest gallery took 217 seconds. Measure time and desktop load before
changing the tests. Keep all assertions, isolated services and approved references.

## Decisions

- Use the guarded gallery runner and keep platforms sequential. Sample system CPU every two
  seconds with iostat and memory pressure every three seconds with sysctl. CPU includes other
  apps. The maximum WindowServer query time is a responsiveness indicator, not input latency.
- Keep separate XCTest calls for now. Of the baseline Mac run, about 10 seconds elapsed
  inside xcodebuild outside the six cases. Some of that work still applies in one session.
  Building the Mac XCTest target took 8.8 seconds. Launching and positioning Agent took
  2.6 seconds total. Compiling the comparator took 3.4 seconds on Mac and 0.9 on the host.
  Running it for 19 captures took 1.0 and 1.3 seconds respectively.

## Changes

- Log the test build, Mac launch and window preparation, each xcodebuild call, the comparator
  build and each comparison separately. The simulator launches Agent inside XCTest.
- Share element checks across targets. Try immediately, retry after 150 ms and pass only
  the remaining time to XCTest. When switching invites, wait for Tool to clear because
  the old and new workspace titles can match.
- Boot the two iPhone clones in sequence. Start Welcome, Secret key and the two role checks
  on the first. Run Join on the second. Keep the Mac case order and shared fixtures.

## Verification

- Instrumented baseline took 218 seconds. Mac took 130 seconds and iPhone took 87 seconds.
  The six Mac xcodebuild test calls used 70.47 seconds including 60.35 in test cases.
  Before their first checks, 21 existence waits consumed 21.51 seconds.
  Two simulator boots overlapped and host CPU reached 100% in two 2-second samples.
  Peak WindowServer response took 216.7 ms. All 38 references matched.
- Immediate Mac checks reduced time in six test cases from 60.35 to 54.05 seconds. The Mac
  group took 123 seconds. One simulator ran all iPhone tests in 117 seconds. Its host CPU
  samples averaged about 35% against 53% with two simultaneous starts. Peak WindowServer
  response took 8.3 ms. The combined run took 242 seconds and all references matched.
- The first staggered run passed on Mac in 121 seconds. On iPhone, checking for the
  creation toast immediately let the test swipe before the toast reliably responded.
  The two-second dismissal assertion failed. Restored the original XCTest waits in
  that test and kept the swipe, dismissal assertion and reference images unchanged.
- Final gallery passed in 199.14 seconds against 218.45 before. Mac took 121 seconds
  with 51.89 in cases and 61.48 in xcodebuild test calls. iPhone took 77 seconds.
  All 38 captures matched. The gallery freshness check, Rust gallery test, rustfmt
  and git diff --check passed. No disposable VM or simulator records remained.
- System CPU averaged 33% against 29% before, and 59% against 53% in the iPhone group.
  Samples at or above 90% dropped from five to three. Both runs peaked at 100%.
  Memory pressure stayed normal. The slowest completed window query took 148.6 ms
  against 216.7 ms before. One run per configuration cannot establish typical latency.
  Repeat before choosing a default for the concurrent full suite.
- The iPhone confirmation cleared near the assertion deadline. The passing test alone
  cannot distinguish a swipe from automatic expiry. Check that separately before
  shortening the wait. Remaining performance experiments are in TODO.md.

### Before XCTest

The four Dec 11 Mac runs with Workspace took 91–102 seconds (median 94), including
48.37–50.52 seconds inside the VM (median 49.12). The 37.81-second Dec 10 guest run
predates Workspace. The old runs shared the host with other tests. The new runs used
the sequential gallery command, so this is a historical comparison, not a controlled trial.

The Mac group rose from 94 to 130 seconds and now takes 121. Guest time rose from
49.12 to 89.17 seconds and now takes 81.30. Secret key and Join account for 46.74
of the 51.89 seconds in the current test bodies. Profile their interactions before
changing VM resources. Even eliminating all 9.59 seconds outside the test bodies
in the six xcodebuild calls would leave most of the gap.

### Mac snapshot and host build

- Keep the stopped Xcode template. `tests/run.sh prepare-mac` suspends a clean clone with
  empty shares before it sees any test inputs. Every Mac run clones the snapshot, sets
  the guest clock to the host time and deletes the disposable clone. The first probe
  checked only the mount directory. One run saw the empty mount and failed to find the
  guest script. Wait for that file before starting tests.
- Run Xcode's build-for-testing on the host with two jobs during VM startup. Reuse
  DerivedData. Transfer the runner, test manifest, precompiled Swift tools and fixtures.
  Require matching Xcode builds. Keep the six isolated invocations inside the guest.
  The first transfer missed the window preferences plist. Adding it restored the run.
- Snapshot alone took 90.54 seconds wall time. With host compilation the first successful
  trial took 74.21 seconds. All 19 Mac captures matched on both runs. The host also
  compiled the XCTest target during the snapshot-only trial as a separate experiment.
  These are Mac-only runs. They do not measure concurrent full-suite performance.
- The prepared snapshot with clock correction and file readiness check took 76.17 seconds.
  All six cases passed and all 19 Mac images matched. The slowest host window query took
  5.0 ms. A second prepare command refused to overwrite the snapshot. Verified removal
  of the pilot, working clone, lock and ownership record. The stopped base and one suspended
  snapshot remain. Shell syntax, formatting, gallery freshness unit test and diff checks passed.

### Concurrent suite

The full command starts Mac, iPhone and non-UI tests together. The slowest group
determines when publication can start. A passing run also verifies both review apps.

- First warm run failed after 88.11 seconds. Mac took 87 seconds, iPhone 82 and local
  tests 69. The lint rejected definitions in `scenarios/mod.rs`. Moved them to the named
  scenario module. The key preview differed on 824 pixels in one row of the iPhone sheet.
  Check that the app reaches the background before bringing it back for the capture.
  Kept every reference and pixel comparison unchanged.
- The large executable transfer ran for over a minute. A two-second process sample
  showed SHA-256 software rounds consuming CPU. Optimize only sha2 in the Cargo test
  profile. Keep the full 65 MiB transfer, all three paths and digest checks.
- After the sha2 change, the 89 library tests took 11.62 seconds instead of 62.32.
  A rebuild took 116.15 seconds through review app verification. All groups spent about
  22 seconds waiting on or compiling the Rust workspace. Build the shared gallery runner
  first so the Mac and iPhone groups can use the same executable without waiting for a
  background build of unrelated binaries. We have not measured the same rebuild twice.
- Check elements after another 300 ms if they were absent at 150 ms. Join starts its
  request after 350 ms. In the first warm pass, the Mac Join test stopped needing
  XCTest's one-second polls. Its test body took 26.1 seconds against 27.9 before.
- The first warm pass took 90.68 seconds including both app checks. Average host CPU
  was 65.7% with 11 of 45 samples at or above 90%. Peak completed WindowServer query
  was 94.7 ms. System memory pressure stayed normal. A process snapshot during the
  run included simulator system apps and extensions alongside the VM. This does not
  establish how much each contributed over the whole run.

| First warm pass                    |     Mac |                              iPhone |
| ---------------------------------- | ------: | ----------------------------------: |
| VM resume or simulator preparation |     8 s |                 12.46 s and 11.24 s |
| Welcome                            |  9.86 s |                             13.87 s |
| Legacy link                        |  2.87 s | Separate simctl check after Welcome |
| Secret key                         | 22.70 s |                             28.05 s |
| Join workspace                     | 27.97 s |                             49.04 s |
| Workspace Tool                     |  2.16 s |                              7.13 s |
| Workspace without roles            |  1.90 s |                              7.01 s |
| Compare 19 images                  |  1.07 s |                              1.41 s |
| Whole group                        |    86 s |                                82 s |

Case times include each xcodebuild invocation. The Mac additionally spent 6.11 seconds
launching Agent and positioning windows. The host built XCTest and tools in 3 seconds
during VM resume. The iPhone group overlaps two simulators. Adding its rows would
double-count time. The Rust runner build took 1 second, publication took 1 second and
review app verification took 3 seconds. The 95 non-UI tests ran in parallel in 17 seconds.

The second warm pass took 91.63 seconds. Mac took 87 seconds, iPhone 81 and non-UI 15.
Publication took 1 second and app verification took 3. CPU averaged 62.8% and reached
at least 90% in 8 of 45 samples. Peak completed window query was 44.7 ms. Memory pressure
stayed normal. Both warm runs matched all 38 images and verified MacBook and Agent Manual.
A 100% CPU peak occurred in both runs. Faster hashing reduced non-UI time but did not
remove contention during startup. The two UI groups finished within six seconds of each
other. Speeding up just the Mac now saves at most that gap at the measured iPhone speed.
