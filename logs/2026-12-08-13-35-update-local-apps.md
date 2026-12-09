# Update the local Apple apps

## Context

The review recordings showed a newer build than the apps installed on the MacBook and Agent Manual.

## Decisions

Use one installer for focused review and for the final step of a successful full test run.

## Changes

Both paths call the same Python installer. It builds both targets first. The build reuses signed
apps when their inputs match.
The installer checks each installed signature and verifies the running executable on each target.

## Verification

Both targets passed the install and executable checks. On the MacBook, pressing Copy showed
the checkmark and then restored the Copy icon. With both builds current and Agent Manual
already booted, repeating the installer took 1.41 seconds.
The unified command reused both signed apps and verified both running targets in 2.43 seconds.
