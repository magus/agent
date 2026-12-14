# Invitation pearl

[Watch the storyboard with sound][film] · 5.9 seconds

A ceramic pearl leaves the sender’s screen. Agent catches it when the recipient opens the invite.
Once the device joins and connects, the pearl becomes the green dot beside its name.

## Source and sounds

The storyboard, [source archive][source], and three 48 kHz WAV files live in `.scratch/`.
Git does not track them. Listen to [copy][copy], [catch][catch], and [connect][connect]
at the film cues below.

The archive includes the animation, screen layouts, sample images, and sound generator.
Unzip it and run `bash render.sh` inside `invitation-pearl/` on a Mac with
Xcode, Node.js, and FFmpeg. The script writes the movie and three WAV files to `output/`.
Use `bash render.sh sounds` to rebuild just the sounds with Node.js and FFmpeg.

[film]: ../../../.scratch/2026-12-14-01-09-welcome-motion/kits/restore/invitation-pearl/output/storyboard.mp4
[source]: ../../../.scratch/2026-12-14-01-09-welcome-motion/kits/invitation-pearl.zip
[copy]: ../../../.scratch/2026-12-14-01-09-welcome-motion/kits/restore/invitation-pearl/output/copy.wav
[catch]: ../../../.scratch/2026-12-14-01-09-welcome-motion/kits/restore/invitation-pearl/output/catch.wav
[connect]: ../../../.scratch/2026-12-14-01-09-welcome-motion/kits/restore/invitation-pearl/output/connect.wav

## When to start

Add this feature in one commit, separate from the Welcome animation. First verify that the
[workspace screens](../workspace-clients/README.md#proposed-screen-map) support the full flow
on Mac and iPhone.

- **Devices (7)** lets an Admin copy an invite link and review incoming requests.
- **Join workspace (3)** opens a link, verifies it, shows the access it offers, and lets the
  recipient request access.
- **Workspaces (5)** shows a pending request and updates it when the Admin decides.
- **Workspace (4)** shows the newly joined device and its connection status for a member
  without Admin access.

## What moves

Each device plays its part independently. The film skips the wait for approval. Use the events
below to trigger the animation, even if they happen hours apart.

| Event | Motion and sound | Film cue |
| --- | --- | --- |
| The link copies successfully | A pearl lifts off the copy button and leaves the screen. The checkmark confirms the copy. | 0.65 s |
| The recipient opens a valid invite | Agent catches the pearl on its lower right tip. Play a light ceramic tap on contact. | 2.35 s |
| The approved device connects | The pearl settles into the connection dot. It turns green and sends out one small ripple with a lower ceramic tap. | 4.65 s |

On iPhone, pair each landing sound with a light haptic tap on the same frame. The film includes
the sounds. Check the timing by feel on a physical phone.

## What to check

- Copying a link confirms only that it reached the clipboard. Opening it still requires the
  recipient to request access.
- Keep the pearl at rest while approval is pending. Skip the green landing if the request fails,
  expires, or is denied, or if the device is offline.
- Play the landing once for the new connection. Skip it on routine reconnects. Admins have no
  device row on Workspace, so skip the dot animation there.
- Keep the controls usable throughout. With Reduce Motion, use a brief highlight in place of
  the flight and ripple. Make each outcome clear with sound and haptics off.
