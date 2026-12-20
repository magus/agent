# Keep the Welcome icon consistent when graphics start late

## Context

The local gallery showed errors. Check whether the [Join issue after Home](2026-12-19-00-43-iphone-join-resume.md)
returned and why the iPhone Welcome icon looks different behind Join.

## Decisions

- Keep the 64 existing references. Noah approved the iPhone Join screenshot with the
  static icon. Save it separately and put it next to the ordinary invite input in Join.
- Check all images and their results before sharing the full gallery. Report elapsed time
  when a run exceeds 100 seconds.
- Keep the toast deadlines and screenshot stability checks in place.
- Capture each platform in a separate VM to reduce contention.
- Bundle the final Metal frame. A device with no GPU available can show it immediately.
  Allow a pending renderer to finish behind Join without replaying the greeting.

## Changes

- Published the initial complete Mac and iPhone reports to `.scratch/gallery/index.html`.
- Replaced the Welcome finish overlay with a transparent Metal render. The original
  256-point tile has 32 points of padding on each side at 2× to preserve its shadow.
  The final fallback uses the existing app icon export without extra lighting or shadows.
- Added a check in `tests/apple/unit/welcome_motion.swift` that renders the last frame
  and compares it with the packaged image. To refresh the PNG, export that texture as
  an sRGB PNG with premultiplied BGRA input.

## Verification

- The initial `gallery.py check` failed. The old report had 17 missing screenshots and
  five iPhone differences. The [earlier focused tests](2026-12-19-00-43-iphone-join-resume.md#verification)
  did not replace the combined gallery.
- In the combined run the Mac window did not settle for the request failure screenshot.
  On iPhone the app returned from Home in 0.18 seconds. Later XCTest found the key lookup
  error, but the screenshot took 11.22 seconds. The four-second toast had disappeared.
  Two other iPhone differences were confined to the Welcome icon behind the sheet.
- The host window query exceeded 350 ms and the runner stopped with exit 75 before
  publication. The incomplete XCTest result lacked its Info.plist. The platform logs and
  iPhone screenshots survived. Host audio used about six CPU cores even after VM shutdown.
- `tests/run.sh mac` passed. All 33 screenshots matched. Join captured the request failure
  in 0.91 seconds. The VM and the development app used identical Mac executables.
- In `tests/run.sh iphone` all UI scenarios passed. The key lookup capture took 0.62 seconds.
  Image comparison failed with exit 101. Nine Join images differed in the same 329,172
  pixels of the Welcome icon behind the sheet. All other 22 iPhone captures matched.
  The gallery check passed with both reports from the same source and all 64 images present.
- A focused iPhone Join run passed the interactions and failed the same nine comparisons
  (exit 101). A repeat under heavy load took 23 seconds for one capture and missed the
  first toast before Home. I stopped the stalled command after XCTest failed. The runner
  removed its VM and exited 1. The published gallery still has both complete reports.
- Both builds included the PNG from `Agent.icon/Assets/agent-icon-square.svg`. Welcome added
  shading over that image. [A previous experiment](2026-12-16-02-18-tahoe-gallery.md#failures-and-controls)
  reproduced the static image by delaying graphics past two seconds. This run did not
  record graphics startup time.
- Verified that the square SVG matches the approved Dec 14 artwork and a fresh export
  matches the PNG. The simulator catalog includes the 640 px still and the 1024 px icon.
- After the change, `tests/run.sh iphone join_workspace` passed all 11 comparisons.
  The key lookup capture took 0.59 seconds. I left the host audio service unchanged.
- In a disposable iPhone VM, `tests/run.sh iphone welcome` passed both normal captures
  and temporary probes for an eight-second load, a missing first-frame callback, no Metal,
  no Metal or still image, and the reduced-motion branch. Both buttons stayed usable.
  The still and live render differed slightly when scaled. After Metal loaded behind Join,
  the icon matched the normal capture exactly. Verified the temporary probes were removed.
- The first unit check compared straight PNG colors with Metal colors multiplied by
  opacity and failed (exit 101). After putting both in the same format, every byte
  matched. `cargo test --test apple_unit_tests welcome_motion -- --exact` passed.
- `python3 packaging/apple/install_review_apps.py` verified the MacBook app, desktop
  helper and Agent Manual. Both app executables matched the gallery VM inputs.

- The combined gallery took 447 seconds and failed on both platforms. Both Join tests
  passed. Focused reruns of the five affected scenarios passed on the same source.
  The combined reports now match 33 Mac and 31 iPhone references. Verified the image
  paths, hashes, dimensions and source with the gallery check before sharing.
