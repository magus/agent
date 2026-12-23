# Welcome motion polish

## Context

Noah asked what would make the Welcome animation cleaner and more beautiful, received the
prototype films, then asked to bring in every recommended change. The shipped motion is
described in the [earlier log](2026-12-14-01-09-welcome-motion.md).

## Decisions

- Leave the settled choices alone: the 790 ms lift, playing on every cold launch, ignoring taps
  and the shared nod and ripple.
- Grow the center pearl on the `glide` curve over 400 ms, as shown in the prototype film.
  `.interaction` covers half the distance in 40 ms, which would still look like a pop.
  The tile uses `.interaction` over 456 ms.
- Cap the timeline at 120 fps rather than removing the cap. On the MacBook, 1/120 gave an even
  8.33 ms between frames. With no minimum, updates ran unevenly and more often than the display.
- The prototype also recolored the Join pearl in dark mode. Left that out because the
  recommendation and films did not include it.

## Changes

- `WelcomeShaders.metal`: in light mode, give the free pearls a soft shadow below instead of a dark
  ring, and turn Create black through bronze instead of gray. Grow the tile from 42% size behind
  the pearl. Sharpen the waterline as Agent sinks and fade the eyes with the head.
- `WelcomePose.swift`: grow the center pearl in, let the antenna follow the wave 60 ms late and
  swing the hand on an arc.
- `Welcome.swift` and the iPhone `Info.plist`: allow 120 fps.
- `WelcomeRenderer.swift`: remove `release_lights()`. The next frame already swaps the light
  texture for a 1×1 one.
- `AppNavigation.swift`: with only pending requests, the wave uncovered an empty screen and the
  picker appeared afterwards. Place the picker under Welcome with the same input and
  accessibility guards as the workspace.
- `Workspaces.swift`: the UI test could still find Add workspace during the greeting.
  `accessibilityHidden` had no effect on controls in the picker's top bar, even when set on the
  controls themselves. Empty the bar's accessibility representation until the greeting ends.
- `WorkspacesTests` now launches through the greeting on iPhone and checks that the picker stays
  out of reach until it ends. The motion test checks the first frame, the light shadows and bronze.
- Updated the [motion notes](../docs/inspiration/2026-12-14-01-09-welcome-motion/README.md).

## Verification

- The app source matches the prototype. Dark iPhone and light Mac films were identical.
  The light iPhone film differed by one color level in a few pixels.
- `tests/run.sh` passed in 243 seconds, including the Mac and iPhone UI tests. Every gallery capture
  matched its approved reference, and `gallery.py check` passed. Lint passed. The motion test fails
  on the old pose, the old shader and a build without the bronze.
- The suite verified Agent and its desktop service on the MacBook and Agent on Agent Manual.
  Recorded cold launches on Agent Manual in dark and light. Both revealed the workspace.
- Installed the debug build on the iPhone 18 Pro. The phone reports build 20261223.0152. Did not open it.
- A scan at 1 ms steps found no visible jumps before the changes. On the M5 Pro each Metal frame took
  under 1 ms of GPU time at 2560×1600. 120 fps has not been checked on an iPhone.
- Recorded the iPhone greeting starting with two pending requests, which the test service approves
  before it ends. The wave uncovers the picker, and the picker stays in place afterwards.
- The first focused UI run could not start. Another project was using both Mac VMs that macOS
  allows at once. Left them running and waited for a slot.

## Follow-ups

- Watch a cold launch on the iPhone 18 Pro to check 120 fps.
