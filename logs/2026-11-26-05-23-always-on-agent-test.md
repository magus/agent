# Define the first iMessage test

## Context

Noah asked for a concrete first test and a configurable agent name.

## Decisions

- Test one private exchange from Noah's iPhone using a word Noah chooses during the demo.
- Default the name to Agent. Noah can choose Joah. Messages uses the mini's configured address.

## Changes

- Replaced the pickup scenario in [the plan](../docs/plans/always-on-agent/README.md) with setup,
  steps, and a pass condition. Moved restart and reminder checks to later milestones.

## Verification

- Checked Apple's Messages settings guide for reply addressing. The on-device test awaits the
  Messages integration and shared memory.
