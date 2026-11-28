# Workspace files plan

## Context

A Mac should be able to send a file that an iPhone can save to Files later, even if the two
devices are never online together.

## Decisions

Store files on the service under workspace-relative paths. File discovery is still open.

## Changes

Added the [workspace files proposal](../docs/plans/file-transfer/README.md#proposed-workspace-files)
and linked it from [TODO](../TODO.md).

## Verification

Checked both staged links against the proposal heading. The plan includes checks for offline
handoff, matching contents, and access from a different workspace.
