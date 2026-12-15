# Verify each iPhone install link

## Context

The Apple test runner does not run the standalone Python installer tests. Noah wants the
installer to enforce its requirements and show what it verified on each run.

## Decisions

Check the actual package and route before sharing the link. Report the transfer separately
because only the phone can confirm installation.

## Changes

- Moved the standalone Python test out of the test tree. The installer checks the bundle ID,
  compares every packaged file with the signed build, and checks executable permissions.
- The install link and manifest use the same paths as the download server. The command stops
  if the page lacks a single install link or the phone changes during the build.
- Check for conflicting routes and public access before serving. Print the package size,
  hash prefix, verified route, allowed phone and expiry. Report partial and full transfers.

## Verification

- Extracted the 12,825,465-byte IPA. Its files matched the signed app and its signature passed.
- All five original checks passed in scratch with the executable name added to the fixture.
  Simulated route conflicts, a changed phone, missing permissions and altered bytes were rejected.
- Followed the install link through the manifest to a full download over localhost. Verified
  byte ranges, denied requests from another address and rejection after expiry. The first run
  used an incorrect simulated process handle. The corrected run passed.
- Code signing and localhost checks needed a rerun outside the sandbox. No live Tailscale
  route was opened and installation on the phone was not repeated.
