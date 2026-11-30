# screen-gallery-review

## Context

The gallery showed which captures changed, but reviewers had to scroll to find a task.
During review, Claude Opus 5.5 Medium spotted the sign-out focus change but struggled to place it.

## Decisions

- Identify each changed capture by platform and task in both the results list and the comparison.
- Keep screenshots as plain images so ordinary clicks leave the reviewer in place.

## Changes

- Added a task directory, links to each platform, and captions for pending, approved, and denied
  workspace requests.
- Added previous and next change links, including a way back from the last change. View in flow
  returns to the capture. Clicking outside the comparison closes it.

## Verification

- Checked the clean report and the four-change report in Chrome at 390 and 1440 pixels wide.
  All 61 captures in the full report were reachable. Its differences matched the recorded run.
- Checked change navigation, platform links, image clicks, and outside-click dismissal.
