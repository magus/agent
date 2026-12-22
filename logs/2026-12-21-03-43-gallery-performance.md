# Gallery performance after Devices

## Context

Find the cost of repeated setup and UI actions as the gallery grows. Use focused runs for
experiments. Reserve full runs for measuring shared load and verifying the final result.

## Decisions

- Keep real gestures, service checks and screenshot stability checks. Retain all 103 images
  so that the timing comparison covers the same screens.
- Use existing service fixtures to start in the right workspace. Each Devices case opens the
  screen with one press. A public test URL would add an app entry point for little benefit.
- Use existing logs for the baseline. The 447 s failure predates Devices. It covered 64 images.
  The 90 s suite was smaller still, with 38 images.
- Keep the full greeting and relaunch checks in Welcome and the Tool member test. Keep the live
  Welcome backdrop for iPhone Join. Its static version has a separate reference.
- Keep separate starting states for incoming requests, the last Admin and an empty list. The
  empty list requires a service response that cannot occur for an enrolled Admin.

## Changes

- Run the failed invite and conflicting edit in the main flow in `DevicesTests.swift`.
  Reuse the open invite and check that the original QR code survives a failed change.
  Check the saved conflict on disk before editing that device again.
- Retry actions directly while their errors are visible. Check that each error clears.
- For tests that start after Welcome, use the Mac Escape shortcut or the simulator's existing
  static Welcome fallback. Use the same iPhone service setup in every app test.
- Copy the replacement key while confirmation is disabled. Wait for the enabled button and the
  original copy icon before capturing. Creation and last-Admin replacement still test the timer
  without pressing Copy.
- Use the existing short press for Settings switches and buttons. Check the current permission
  values before waiting for a change.

## Verification

- The last five Devices galleries took 288, 290, 296, 287 and 295 s. These runs included
  pending image differences. The latest passed all 28 UI methods and failed comparison
  before the 45 new or updated references were accepted.
- In that run the Mac group took 275 s and the two iPhone workers together took 228 s.
  Devices took 106 s on Mac and 167 s on one phone. Saving the 19 Devices images on Mac took
  13.7 s. Most of the time went to launching and interacting with the app.
- Focused Devices runs took 71.45 s on Mac and 106.47 s on iPhone after combining the two
  paths and skipping repeated greetings. Earlier focused times were 97–102 s and 135–146 s.
  The phone took 100.32 s with the direct retries. Each matched all 19 references.
- Moving the pointer to the target before the XCTest press took 72.85 s on Mac. Removed it.
- Focused Mac Join passed all 11 comparisons in 26.06 s. Mac Workspace settings passed all six
  in 19.77 s. These times exclude VM setup and image comparison.
- `tests/lint/run.sh` passed formatting, Clippy and all five lint tests.
- Ran `tests/run.sh` once. Setup, testing and gallery publication took 224 s. Verifying the
  MacBook and Agent Manual took another 12 s, for 236 s total. The Mac executable matched
  the one in the VM. All 130 non-UI tests in the standard run passed in 26 s. The separate
  deployment test stayed excluded as usual.
- All 14 Mac and 12 iPhone XCTest methods passed. All 52 Mac and 51 iPhone captures matched.
  `python3 tests/ui/screen_gallery/gallery.py check` and `git diff --check` passed.

The table compares the last 103-image run before the change with the full verification run.
Times include XCTest startup. Counts follow the scenario that takes the picture. For example,
Join captures the pending workspace and Secret key captures the Admin workspace.

| Scenario           | Images per platform | Mac before → after | iPhone before → after |
| ------------------ | ------------------: | -----------------: | --------------------: |
| Devices            |                  19 |     106.4 → 73.8 s |       166.9 → 110.0 s |
| Join workspace     |                  11 |      34.7 → 25.4 s |         56.0 → 49.9 s |
| Secret key         |                   5 |      28.6 → 24.7 s |         35.0 → 26.3 s |
| Workspace settings |                   6 |      26.9 → 17.1 s |         32.1 → 23.1 s |
| Settings           |               2 Mac |      23.9 → 17.0 s |                     — |
| Workspaces         |                   3 |      18.1 → 16.9 s |         25.1 → 20.0 s |
| Welcome            |     2 Mac, 3 iPhone |      14.9 → 12.3 s |         30.4 → 30.6 s |
| Workspace          |                   2 |      15.0 → 10.1 s |         33.9 → 26.6 s |
| Toast              |                   2 |        2.8 → 1.8 s |           3.6 → 3.4 s |

Mac took 203 s and set the total. The two phones finished in 166 s, so moving tests between
them would not have shortened the suite. The main Devices test captured 11 states in order.
The remaining cases covered requests (3), last Admin (3) and load failure followed by an
empty list (2). Saving all 19 took 13.1 s on Mac and 13.8 s on iPhone.
