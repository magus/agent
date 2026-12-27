# Screen gallery

> [Prepare the test VM](../../../docs/tests/tests.md#prepare-the-test-vm) once with
> `tests/run.sh prepare`. Each UI command uses a fresh copy of this VM.

1. **Run the tests** from the repository root in your usual macOS login.

   ```sh
   tests/run.sh
   ```

   Use `tests/run.sh gallery` to refresh both platforms without installing review apps or running
   unrelated tests. Use `tests/run.sh mac` or `tests/run.sh iphone` to inspect one platform
   without replacing the combined gallery.

   The full suite tests that changing the Copy icon makes an old gallery fail the freshness check.
   Before publishing the gallery from this run, it checks whether the app or capture inputs
   changed during testing. If they changed, the suite fails and keeps the previous gallery.

   To run one scenario, use `tests/run.sh mac join_workspace` or
   `tests/run.sh iphone join_workspace`. Choose `welcome`, `secret_key`, `join_workspace`,
   `workspace`, `workspaces`, `workspace_settings`, `devices`, `clients`, `loading` or `toast`.
   Use `tests/run.sh mac settings` for Mac app settings.
   A focused iPhone run uses one disposable simulator. The command
   prints the dated output directory. Find the images and report under `run-1/mac`
   or `run-1/iphone`. Secret key also checks the Admin image captured after creation.
   Workspace checks the Tool and no-role states. Join captures the pending request.
   Workspaces checks approval, switching, and Add workspace. Devices covers invites, requests,
   names, role changes and the last Admin warning. Clients covers the list, an empty workspace
   and a failed load.

   The `loading` scenario turns on Reduce Motion on the disposable test device.
   The test service waits for each screenshot before it returns the workspace list,
   device list, invite or client list.

   Focused runs compare the images they produce and fail if none appear.
   Run the whole platform to check for missing images.
   Both modes reject unregistered screenshots. Correct the path in the Swift test or add the
   new state to `core/capture/sections.rs`.

2. **Open the [current gallery](../../../.scratch/gallery/index.html).** Every run that passes its
   tests and captures every screen replaces it. New and changed screens are marked for review.
   The command still exits 1 until they have approved references.

   If a test fails or a screen is missing, the current gallery stays as it was. Open the failed
   run's `run-<number>/gallery/index.html` from the terminal output to see what it captured.
   A failure before either platform writes a report leaves only logs.

3. **Review the change.** Click the changed Mac or iPhone capture. **Before** is the saved
   reference. **After** is the image from this run. Drag the divider to compare them, or
   select **Diff** to highlight changed pixels.

4. **Update an expected change.** Copy the reviewed **After** image into [screens](screens/),
   keeping its path relative to the gallery directory. Repeat for each capture you want to accept.

   Set `gallery` to the directory containing the `index.html` you opened. Set `image` to the
   capture’s path inside it, ending in `macos.png` or `iphone.png`.

   ```sh
   gallery='.scratch/gallery'
   image='section/flow/state/macos.png'
   mkdir -p "tests/ui/screen_gallery/screens/$(dirname "$image")"
   cp "$gallery/$image" "tests/ui/screen_gallery/screens/$image"
   ```

   For a new capture, the same command creates its first reference. For an unexpected change,
   fix the UI and keep the existing reference.

5. **Verify the update.** Run the suite again and confirm the reviewed captures match.

   ```sh
   tests/run.sh
   ```

## Sharing an existing gallery

If you share the gallery later, check it against the files on disk at that time.

```sh
python3 tests/ui/screen_gallery/gallery.py check
```

If the check fails, run `tests/run.sh gallery` for fresh screenshots.

## How the suite publishes the gallery

Mac tests use the same signed app as the MacBook. [XCTest](core/xctest/macos/ScreenCapture.swift)
places a panel directly behind Agent in the VM. It ignores clicks and leaves Agent in focus.
XCTest captures the window on black and then on white. It waits at least 200 ms between
captures of the same color. Both 2000 × 1480 PNGs must match their previous captures exactly.

The color on black includes the window, sheets and shadows. White shows how much
background is visible through each pixel. [WindowFrame](core/xctest/macos/WindowFrame.swift)
uses the difference to restore transparency. The gallery keeps the rounded corners and
their shadows without including the desktop.

The Toast section shows the shared SwiftUI `ToastView` in isolation. Each platform's XCTest
target uses `ImageRenderer` to capture the styles and compare how messages fit, shrink and
truncate. These images use the same reference comparisons and publishing checks as screenshots
of the running app.
Use the Secret key and Join workspace tests to check placement and dismissal in the app.

Before building, the runner calls `gallery.py source-id`. It reads the app code, assets,
and files used by the screenshot tests. It calculates one value from their names and contents.
Saving an edit to the Copy icon changes that value immediately, even before a Git commit.

The Mac tests write screenshots and a report listing the Mac images. The iPhone tests do the
same for their images. Each platform writes `report.json` with the value from before the build.
Only the combined gallery wraps the data in `report.js` so a local file can load it directly.
The runner calls `gallery.py publish` with those two directories. It checks each expected
capture on both platforms and verifies that both reports match the files on disk. In a
[repeatability check](../../../docs/tests/tests.md#repeatability), it builds the viewer for
failed attempts, screens to review and the final pass. A failed attempt keeps its own gallery.

A new or changed screen fails its platform's Rust test, just as a failed assertion does. Each
platform writes an empty `passed` file once its UI tests pass, so the runner can tell them apart.

The Python commands live in `gallery.py` beside the Cargo test `gallery_test.rs`. The Rust tests write the
reports through `core/capture/gallery_index.rs`. The web page and its build script live in `viewer/`.

## Add a screen check

Start with the test that already reaches the state. Assert what should be visible, then save the
capture there. For example, Create workspace captures `workspace_role_admin` on arrival.

Keep distinct layouts such as empty lists, inline errors and confirmation dialogs. When a
failure only shows a toast, check its message and recovery in the test. The Toast gallery
already covers the shared appearance and message widths.

If no test visits the state, set up the starting data in the service fixture. For example,
the Devices tests start with an existing workspace and open the list in one tap. For a
component that can be reviewed in isolation, render the view directly as
[ToastTests](core/xctest/shared/ToastTests.swift) does.

- Put XCTest cases under `macos/<screen>/` and `iphone/<screen>/`. The two targets in
  `tests/ui/UITests.xcodeproj` discover Swift files in their platform directories.
  Use the same class and method names, such as `WorkspaceTests/test_workspace_role_tool`.
- Call `try save("agent/workspace", "workspace_role_tool")` after checking the state.
  The Mac test attaches to the app Rust launched. The iPhone test launches the simulator app.
- Expose `service.rs` from each screen's `mod.rs` so scenarios can call `welcome::service::start()`.
  Define each starting condition once in `screens/agent/<screen>/service.rs`. Use the real
  isolated service and simulate only the responses needed for the scenario.
- Add captures to an existing scenario when it already reaches the state. For a new scenario,
  put the service setup, XCTest calls and service checks in `runners/scenarios/<screen>.rs`.
  Name its entry point `run`. Define `ESTIMATED_SECONDS` beside it with an iPhone estimate
  for the whole scenario, including every role. Use a similar scenario for the first
  estimate. Declare the module in `runners/scenarios/mod.rs` and add
  `scenario!(<screen>)` to `runners/scenario_list.rs`.
  Mac runs the list in order. The [iPhone runner](runners/iphone.rs) assigns the longest
  remaining scenario to the simulator with the least work. The next phone starts installing
  Agent when the previous phone begins its first capture. Use the median `Scenario` time
  in `run-1/iphone.log` across several successful full runs to update the estimates.
  Keep shared device and context code in `core/runner/` and service setup in `core/service/`.
- Keep screen tests in `iphone/` and `macos/`. Each target also includes `core/xctest/shared/`
  and its own platform folder under `core/xctest/`.
- Use `appears(within:)` and `disappears(within:)` from `core/xctest/shared/` to check an element
  immediately and wait only if needed. Keep assertions and the screenshot stability checks.
- Add a new visible state to its screen’s column in `core/capture/sections.rs`. That entry sets its
  position and label in the gallery and requires a capture from each platform. For Mac-only
  screens, add the scenario name to `MAC_ONLY` in that file. Use the same name for the flow.
  For another product, add its own entry in `SECTIONS`. The folder name alone adds no group.

Both platforms write `agent/<screen>/<state>/<platform>.png`. Each simulator writes its own
gallery directory, which the runner copies before the host deletes the VM.
