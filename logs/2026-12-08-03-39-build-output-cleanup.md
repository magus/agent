# Build output cleanup

## Context

Old suites and screen-specific capture runs filled the build directory and produced multiple
review URLs. Noah wants reusable build products in `.build/` and disposable output in `.scratch/`.

## Decisions

- Publish one gallery after both platforms report. Keep the current gallery available while
  preparing its replacement, including when references differ.
- Date suite diagnostics and worker jobs using local time. Keep failed job output for diagnosis.

## Changes

- Name the shared Xcode build directory `.build/UITests` after the project and remove the
  screen name from simulator setup.

- Move suite outputs into dated scratch folders. Merge the final or failing run for review and
  discard the separate platform capture directories. The desktop listener uses a transient job
  ticket to reach scratch output. A successful job removes its logs after returning the output.
- Preserve the latest Save key captures at `.scratch/gallery/index.html`. Delete all 15 old
  Save key runs, seven retired XCTest builds, five obsolete test/cache directories, the root
  build logs, two usage snapshots and three obsolete executables. Move the older suite and job
  diagnostics into dated folders in the cleanup archive.

## Verification

- Moved the existing Xcode build directory to `.build/UITests` and ran `build-for-testing`
  for the iPhone simulator. The build passed and the old directory stayed gone.
- Matched the published report and every PNG against the last Save key gallery.
- Used the background test account to verify cross-account output and removal, successful and
  failed jobs, and same-minute naming collisions. Checked the deletion and migration manifest.
