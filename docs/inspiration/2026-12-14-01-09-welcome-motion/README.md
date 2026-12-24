# First Hello

[Compare the two endings on iPhone][endings] · [Watch the workspace reveal on Mac and iPhone][reveal]

[Watch the original app recording][apps] · [See the nod and lift at one-third speed][slow]

The 12-second recording shows the Mac test VM and iPhone simulator. The test recorder was
silent, so the preview adds the app’s synthesized chime at the tap. The original
[Take 9 study][film] runs for 11.1 seconds.

The app adds a 520 ms entrance before the recorded orbit. The three device pearls enter
from the left, top, and right. Each joins its orbit at the same speed and direction.
The center pearl grows in over 400 ms as they arrive. They meet in a flash of blue and gold.
The tile grows out from behind the pearl over 456 ms on the `.interaction` curve.
Agent waves and nods. The antenna follows the wave 60 ms late. The tile dips 3.5 points with
Agent. On a fast launch they reach the bottom of the nod at 3.99 seconds.
The same ripple moves through the dots in both endings. It starts at the tile and travels
for 790 ms. It stretches to reach the corners of wide windows.

## With a workspace

Agent stays centered. As the tile recedes to 94% on the `.interaction` curve, the surface
bends the light around its edges. The tile slips under first, followed by the hands, antenna
and face. The wave clears the dots behind it to reveal the live workspace. With only pending
requests, it reveals the workspace picker. The workspace
accepts input when the wave ends, 4.78 seconds into the [full greeting][cold].

## Without a workspace

Both pearls leave Agent’s hands at the bottom of the nod. The tile rises as the ripple spreads.

The title stays fixed under the tile. The whole word comes into focus as the shadow lifts.
The pearl trails cross the front of the tile. The pearls arc around the title, land 280 ms
apart, and stretch into buttons. Both labels rise together so people can read both choices.

The tile uses the `.interaction` curve, `cubic-bezier(0.2, 0.8, 0, 1)`, over 790 ms.
It covers half the distance in 80 ms. The 400 ms version reaches halfway in 40 ms.
The longer version gives the eye more time to follow the pearls as they separate.
The buttons keep their gradual 1.09 and 1.03 second curves. Their labels rise over 580 ms.

## Launch and recovery

The [Mac and iPhone app][welcome] starts the workspace check and the greeting together.
If the check takes longer than 808 ms from the first frame, the pearls keep circling.
They spend 240 ms easing into a steady orbit. When the check finishes, they spiral in
from their current positions. The rest of the animation keeps its original timing.

[Watch a delayed reply on both platforms][delay] · [Full iPhone launch][delayed-phone]

If the lookup fails, the pearls still form both buttons and touch effects stay active.
Either button retries the lookup. A brief message appears only if that attempt fails.

Taps, clicks, and drags leave the greeting playing. Pressing Escape on Mac does too.
Resuming the app or returning from Create or Join keeps the current screen.
Reduce Motion, VoiceOver, and incoming invitations skip the greeting.
If the app skips the greeting while checking for workspaces, two placeholders hold the
buttons’ positions until the check finishes.

## Touch

Take 9 demonstrates touch from 6.3 seconds onward. After the greeting, tap or click the background
to send a ripple through the dots. Drag to guide Agent’s gaze. Tap the icon and Agent ducks,
springs back, and smiles. The app plays the two-note ceramic chime heard at 9.85 seconds
in the film.

[Watch the original touch study on its own][touch] · 4.8 seconds

## Edit the studies

The recordings, studies, [source archive][source], and [antenna chime][chime] live in
local `.scratch/`. The app uses the [Swift source][welcome] and [Metal shader][shader] in Git.

Unzip the archive and run `bash render.sh` inside `first-hello/` on a Mac with
Xcode, Node.js, and FFmpeg. The archive contains the 3D model, animation, sound generator,
and both screen captures. The script writes the full-size movies to `output/`.
Run `bash render.sh 400` to render the faster lift in `output-400/`.

These are design studies. The [invitation pearl](../../plans/invitation-pearl/README.md)
has its own film, sound files, and plan.

[endings]: ../../../.scratch/2026-12-14-23-44-welcome-ripple/two-endings.mp4
[delay]: ../../../.scratch/2026-12-15-01-36-welcome-orbit/slow-lookup.mp4
[delayed-phone]: ../../../.scratch/2026-12-15-01-36-welcome-orbit/full-iphone.mp4
[reveal]: ../../../.scratch/2026-12-14-23-44-welcome-ripple/workspace-reveal.mp4
[cold]: ../../../.scratch/2026-12-14-23-44-welcome-ripple/iphone-launch.mp4
[film]: ../../../.scratch/2026-12-14-01-09-welcome-motion/take9/first-hello.mp4
[touch]: ../../../.scratch/2026-12-14-01-09-welcome-motion/take9/touch.mp4
[source]: ../../../.scratch/2026-12-14-01-09-welcome-motion/take9/source.zip
[chime]: ../../../.scratch/2026-12-14-01-09-welcome-motion/take9/release/first-hello/output/antenna.wav
[welcome]: ../../../src/clients/apple/shared/screens/welcome/Welcome.swift
[shader]: ../../../src/clients/apple/shared/screens/welcome/rendering/WelcomeShaders.metal
[apps]: ../../../.scratch/2026-12-14-01-09-welcome-motion/native/first-hello.mp4
[slow]: ../../../.scratch/2026-12-14-01-09-welcome-motion/native/nod-and-lift-slow.mp4
