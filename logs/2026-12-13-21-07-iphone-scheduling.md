# iphone-scheduling

## Context

The shared scenario list used to assign Join to the second iPhone simulator. We compared
one and two active simulators in the same prepared VM to decide whether to keep that split.

## Decisions

- Keep one shared registration per scenario and the existing Mac order. Use only one
  simulator for focused runs.
- Keep two simulators. Give the longest remaining case to the least busy simulator.
  Ten earlier two-phone VM runs on December 13 (18:33–20:37) had median iPhone
  `xcodebuild` times of 47.40 s for Join, 25.97 s for Secret key, 12.03 s for Welcome
  and 12.30 s for Workspace (both roles summed per run). Rounded to seconds, the
  groups total 47 s and 50 s.
- Require an iPhone estimate beside each scenario's `run` function. This replaces
  the name lookup and 12 s fallback so a rename cannot silently change the estimate.
  Log actual scenario times on both platforms for manual review.

## Changes

- Removed simulator assignment from the shared scenario type and list. The iPhone
  runner schedules the selected cases, claims one phone per nonempty group and waits
  for all groups even if one returns an error. Mac still runs in registration order.
- VM preparation and the iPhone runner read the same count from `device.json`.
  The existing snapshot already has two phones.
- Each registration reads `ESTIMATED_SECONDS` from the scenario module. Only iPhone
  needs an estimate. Both platform logs include elapsed time per scenario, including
  all roles and service checks. The scheduler never reads previous results.

## Verification

`/usr/bin/time -p tests/run.sh` measured each full command in a fresh clone of
`agent-gallery-ready`. For the serial control, we removed Join's assignment so all
four scenarios ran on slot one. The other phone stayed idle. Group times overlap.

| Scheduling | Wall (s) | iPhone (s) | Mac (s) | VM (s) | Local (s) | Peak host query (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original split | 84.24 | 55 | 60 | 80 | 32 | 7.0 |
| Serial | 115.79 | 95 | 55 | 112 | 14 | 5.0 |
| Serial | 117.86 | 98 | 56 | 115 | 13 | 7.3 |
| Scheduled | 78.58 | 55 | 59 | 77 | 13 | 4.8 |
| Scheduled | 79.62 | 55 | 60 | 77 | 13 | 6.2 |
| Scheduled | 79.62 | 56 | 60 | 77 | 16 | 4.5 |
| Required estimates | 79.48 | 54 | 58 | 77 | 18 | 5.2 |

- Median wall time fell from 116.83 s with one active phone to 79.55 s across the
  four runs with the scheduler (32% less time). Mac finished last in all four.
- Both two-phone approaches gave Join its own simulator. The new scheduler removes
  the manual assignment. We saw no evidence of a faster iPhone group than the old split.
- All seven full runs passed all 38 comparisons and verified MacBook and Agent Manual.
  Checked XCTest destinations and order in each log. Each case ran once per platform.
  `gallery.py check` passed and no disposable VM or simulator remained.
- `tests/run.sh iphone join_workspace` passed in 63.88 s. The log showed one
  simulator, only Join and ten matching captures.
- All four scheduling tests ran in the local group. `tests/lint/run.sh` passed,
  including formatting and Clippy.
- The balancing test uses synthetic names and durations. With required estimates,
  each platform logged all four scenarios once. On iPhone, Join took 47.29 s and
  the other phone ran Secret key (25.40 s), Welcome (12.39 s) and Workspace (12.29 s).
- Tested both setup loops with stand-ins for simulator and XCTest commands. Fixed a
  missing `id=` prefix in the check. Bash 3.2 continued after a failed standalone
  `[[ ... ]]` under `set -e`, so preparation now explicitly rejects invalid counts.
  Counts 1, 2 and 3 produced the expected commands. Counts 0 and −1 stopped before
  creating any devices. We kept the existing snapshot and did not rerun `prepare`.
