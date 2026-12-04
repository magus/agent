# Screen gallery

Run the suite with `tests/ui/worker/run.sh` from your usual login. Open the gallery path
printed by the worker. It captures the Mac app and iPhone simulator in the off-console `tests`
login. Terminal in that account needs Accessibility and Screen & System Audio Recording access.

From a shell in the off-console tests session, set the flow directory name to run one group.

```sh
AGENT_GALLERY_SCREEN=linked_devices cargo test --lib screen_gallery
```

The report opens from disk with all captures in view. Read each flow from left to right.
Each state has one titled frame. Platform badges identify the Mac and iPhone captures stacked
inside it. Variations appear below the main flow. To add a state, give it a short title and
place it in a column in `screen_gallery.rs`. Add a note if the starting state or action needs explanation.

Each screen appears once in the picker. Search by title, flow, platform, or note. Matching changes
appear first. Choosing a state fits its whole frame and marks its title bar in blue.
On the board, press ↑ or ↓ to visit screens. Within each flow, ↓ reads across one row before
moving to the row below. Press ← or → to visit changes in the same order.
Click an unchanged screenshot to inspect it on its own. Drag to pan, pinch to zoom,
or use Ctrl and the mouse wheel. The board extends behind the toolbar. Press Escape or choose
**Fit all** to fit the whole board below it. You can interrupt a move by panning or selecting
another screen. With Reduce Motion enabled, the board moves immediately.
Right-click a screenshot to open the original image.

An orange border marks a state with changes. Each changed platform has a numbered orange badge.
Click that badge or its image to open the comparison. Drag the divider or choose **Before** or
**After**. On a phone, pinch the image to read small text. **Diff** fades matching pixels.
The percentage shows how many pixels exceeded the
comparison tolerance. **Markers** outlines changed regions. The arrows visit the next or
previous change and keep your comparison settings. Choose **Close** to return to the same position and
zoom on the board. A missing reference fails the test and leaves the new capture available.

To accept a change, copy the exact image you reviewed to its matching reference path.
Each state has a directory under `screens/<section>/<flow>/`. For example:

```sh
cp target/screen-gallery/workspace/linked_devices/device_access/macos.png \
   tests/ui/screen_gallery/screens/workspace/linked_devices/device_access/macos.png
```

Rerun the screen to check that it matches the new reference.

## Coverage

| Screen | What to look for |
| --- | --- |
| Linked devices | Admin-only iPhone, Tool-only Mac, Mac with both, current device alone, removing the last admin |
| Workspace | Admin review, manual link and incoming invite, secret-key entry, wait, denial, approval, opening an existing link, replacing and saving a key |
| Onboarding and startup | First launch with no workspace, initialization failure with retry |
| Conversation | Saved messages, list or sidebar, search, create error, tool results, answer choices, full-size screenshot |
| Composer | Unsent text and enabled Send button with no command devices |
| Conversation settings | Model, reasoning effort, default devices |
| Devices | Paired peer, rename, revoke confirmation, manual pairing |
| ChatGPT | Signed out, signed in, sign-out confirmation |
| Markdown | Line breaks, inline code, indentation, and the end of a long JSON string after scrolling |
| Conversation JSON | Saved conversation, empty OpenAI events |
| Desktop permissions (Mac) | Accessibility and screen recording status, capture action |

Each flow directory contains the Rust steps for Mac and the Swift steps for iPhone when those
platforms have coverage. Its state directories contain the reviewed `macos.png`, `iphone.png`,
and any appearance variants such as `macos.srgb.png`. Add the state to `screen_gallery.rs`
using its directory path. A fixture used by one flow lives beside that flow’s steps.

Shared drivers live in `core/capture/` and pixel comparison lives in `core/compare/`.
The suite builds the viewer once after the batch. For a direct Cargo run, build the viewer in the same checkout with
`bash tests/ui/screen_gallery/viewer/build.sh target/screen-gallery` once the report exists.

Each Mac launch uses the regular signed app, a private home, and English in dark appearance.
Each simulator run creates an iPhone 17e on iOS 26.5, sets dark appearance and a fixed status
bar, then deletes the simulator. Both platforms use sample data and a loopback service.

The Desktop Permissions window reads the Mac’s actual privacy settings. System Settings,
the external login website, and the share destinations belong to the OS or another app.

Every Mac capture uses the full 1000 × 740 point window, including the background of any sheet.
The Mac references use macOS 26.6.2 at 2× (2000 × 1480 pixels). The iPhone captures include
the full simulator display. If a future scenario specifically tests another window size, name
that size in the capture title or note.
The comparator allows four sRGB levels per channel on Mac. It allows twelve at the outer two
pixels and in the native empty-search sidebar, where the same glyph differed by eleven levels
between captures. On the simulator, unchanged popover shadows varied by up to three levels per
channel, which is the simulator tolerance. A full iPhone capture can include the system home
indicator. On the 1170 × 2532 iPhone capture, comparison ignores the 417 × 15 pixel rectangle
at (377, 2493) where iOS draws that bar. The gallery still shows the complete image. Both platforms require the same image dimensions.
Invite tests use the fixture’s normal response time. Only an already-linked workspace offers a
compact sheet. The full-height link form has no drag handle.
A Mac confirmation capture records whether Agent is frontmost and uses the matching reference.
The background reference shows the native dialog without the active Cancel focus ring.
The generated test secret is redacted within its text bounds. It can wrap onto two or three
lines on Mac and three or four lines on iPhone. The capture measures the text height to select
the reference. The report shows the same reference used for the full-image comparison.
The countdown fixtures show the instant a request reaches zero, before the requesting app
receives its next status update.

The off-console test desktop renders in sRGB. When a screen has a reviewed sRGB reference,
the driver selects it from the captured image profile and window activation state. Other
screens use the usual reference. This keeps the same pixel tolerance on both displays.
