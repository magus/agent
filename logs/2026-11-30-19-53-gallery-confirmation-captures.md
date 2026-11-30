# gallery-confirmation-captures

## Context

A Mac revoke screenshot showed the underlying Devices sheet after the test observed the dialog.

## Decisions

- Check the dialog title in the final PNG for the revoke and sign-out scenarios.

## Changes

- Both scenarios wait for the confirmation question. Apple Vision reads the saved screenshot
  after cropping and the test fails if the question is missing.

## Verification

- Vision found the revoke question in the reference and did not find it in the failed capture.
- Both Mac scenarios passed independently against their existing references.
- Reran all four previously failing Mac scenarios together three times, then ran the full gallery.
  Each scenario passed all four times. All 61 captures matched in the full run (167.96 seconds).
- Checked the four reference images against their intended states. In both original one-pixel
  failures at (577, 64), red shifted from 90 to 95 in sRGB. The Mac tolerance there is four.
  Kept the existing references and tolerance.
