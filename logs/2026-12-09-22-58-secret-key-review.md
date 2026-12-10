# secret-key-review

## Context

Join calls the credential a secret key. The creation screen previously titled it “Save key”.
Small differences between Mac capture environments also made the copy changes harder to review.

## Decisions

- Use “Secret key” as the screen title. The title introduces the term before the warning.
- Refresh the six older Mac references from a local capture of the previous app build.
  Keep the title change and new Join captures open for visual approval.

## Changes

- Rename the title in the app, wireframes, plan, and gallery. The Mac and iPhone tests find the key
  by a test identifier so the identically named heading can never be mistaken for its value.
- Show “Keep this key private.” on both platforms. The button still says “I saved my key”.
- On this screen, VoiceOver identifies the key as “Secret key” and exposes its displayed value
  when focused. It names the copy icon “Copy secret key”. After copying, its label and
  announcement are “Secret key copied”. Toast announcements repeat their visible messages.

## Verification

- Compared the previous Mac build with the six original references. Each image differed at
  234 or 240 pixels, limited to the traffic lights and small parts of the Welcome artwork.
  That older driver also failed later on Join input, after collecting the six reference images.
- Installed the current build on the MacBook and Agent Manual and verified both running apps.
- Both current app interaction checks passed. The visual comparisons exited nonzero for the
  expected title comparisons and new Join captures. Verified the published gallery and its private HTTPS link.
