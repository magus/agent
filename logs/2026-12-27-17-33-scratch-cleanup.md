# Clean up old scratch files

## Context

`.scratch/` had grown to 41 GB, mostly test runs, old builds and repo copies. Noah asked what to keep
and approved permanently deleting the rest in two passes on December 27, 2026.

## Decisions

- Keep what is still in use or cannot be recreated: the current gallery, the unfinished connection
  work, reference screenshots, icon concepts, and the welcome and invitation pearl films and source.
- The first pass kept every folder a log linked to. The second dropped that rule, since scratch links
  are optional. Some links in older logs no longer open. Their written results remain.
- Keep `2026-11-27-02-06-passwordless-workspaces/rehearsal.tar`, a copy of 41 conversations from
  November 27. It may be the only copy. The migration backup is no longer at its recorded path on the
  Mac mini, and the current service data there contains none of those conversation IDs.
- Delete the saved patches for paired app updates, tests on the mini and the direct Tahoe image. None
  applied to the current code. The first two approaches had been rejected.
- Leave the wireframe references in `.scratch/`. Noah is fine with the wireframes linking there.

## Changes

- Deleted old test runs, finished experiments, early prototypes, app builds and undated leftovers.
- Trimmed the welcome, debug-overlay, loading-skeletons, suite-performance and iphone-install folders
  to their linked files and the images those pages load.
- Noah removed the last seven approved folders with `sudo`. They held files owned by user ID 502,
  which has no account on this Mac.
- `.scratch/` is now 164 MB in 13 folders.

## Verification

- After each pass, compared the recorded list of kept files with the disk. None were missing or
  changed size.
- Every scratch file linked from `docs/` still opens at its path.

## Follow-ups

- Noah decides whether the 41 conversations in `rehearsal.tar` still matter. If so, move the archive
  out of `.scratch/`, which may be cleared at any time.
