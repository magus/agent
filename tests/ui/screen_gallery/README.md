# Screen gallery

Run from the repository root on the Mac used to record the references. The terminal running
Cargo needs Accessibility and Screen & System Audio Recording access to capture the Mac app.

```sh
cargo test --lib screen_gallery
open target/screen-gallery/index.html
```

To review one screen on both platforms, set its directory name as the filter.

```sh
AGENT_GALLERY_SCREEN=linked_devices cargo test --lib screen_gallery
```

The gallery groups scenarios under Workspace, Conversations, Devices, and ChatGPT.
Choose a changed screen at the top to compare it, or choose a task from the directory.
Close the comparison to return to the current screenshot. Previous and next links move between changes.
Each scenario has a row per platform. Read steps from left to right. Alternatives stack in the
same column. Captions describe the action or starting state of each independent capture.
Edit `flows.rs` to place a capture in a scenario. The gallery lists captures from that run.
Right-click an image to open it at full resolution. Changed captures have an amber outline.
Click the outlined screenshot or **Compare changes** to open a full-screen comparison.
Drag the divider, or click **Before** or **After** to see either capture in full.
**Diff** fades unchanged pixels. The percentage beside it counts the pixels that exceeded
the comparison tolerance. **Markers** outlines changed regions and is on by default.
A missing reference fails the test and leaves the new capture available for review.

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

Mac sheets are cropped to their accessibility bounds. The Mac references use macOS 26.6.2 at 2×.
The comparator allows four sRGB levels per channel on Mac. It allows twelve at the outer two
pixels and in the native empty-search sidebar, where the same glyph differed by eleven levels
between captures. On the simulator, unchanged popover shadows varied by up to three levels per
channel, which is the simulator tolerance. Both platforms require the same image dimensions.
The iPhone invite fixture holds the status response for one second through initial sheet
presentation. See the [iPhone invite TODO](../../TODO.md) to reproduce the issue with a fast reply.
The generated test secret is redacted within its text bounds. A Mac key can wrap onto two or
three lines. The save-key test accepts either reviewed layout and compares the entire sheet.
The countdown fixtures show the
instant a request reaches zero, before the requesting app receives its next status update.
