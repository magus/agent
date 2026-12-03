# Screen gallery

Run from the repository root on the Mac used to record the references. Cargo uses npm to build
the local viewer. The terminal needs Accessibility and Screen & System Audio Recording access
to capture the Mac app.

```sh
cargo test --lib screen_gallery
open target/screen-gallery/index.html
```

To review one screen on both platforms, set its directory name as the filter.

```sh
AGENT_GALLERY_SCREEN=linked_devices cargo test --lib screen_gallery
```

The report opens from disk with all captures in view. Read each flow from left to right.
Each state has one titled frame. Platform badges identify the Mac and iPhone captures stacked
inside it. Variations appear below the main flow. To add a state, give it a short title and
place it in a column in `flows.rs`. Add a note if the starting state or action needs explanation.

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
For a new screen, create its directory under `references/<platform>/` first. For example:

```sh
cp target/screen-gallery/macos/linked_devices/mixed_access.png \
   tests/ui/screen_gallery/references/macos/linked_devices/mixed_access.png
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

Mac scenarios live in `screens.rs` and `linked_devices/`. Simulator scenarios use the same
service fixtures and run through XCTest in `Gallery.swift` and `linked_devices/`. Add captures
to the relevant screen. Give each state a stable name and wait for the control or message that
distinguishes it. Removing a scenario also means removing its reference from `references/`.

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
channel, which is the simulator tolerance. Both platforms require the same image dimensions.
The iPhone invite fixture holds the status response for one second through initial sheet
presentation. See the [iPhone invite TODO](../../../TODO.md) to reproduce the issue with a fast reply.
The generated test secret is redacted within its text bounds. A Mac key can wrap onto two or
three lines. The save-key test accepts either reviewed layout and compares the entire window.
The countdown fixtures show the instant a request reaches zero, before the requesting app
receives its next status update.
