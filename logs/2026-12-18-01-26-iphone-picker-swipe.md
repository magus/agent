# Track iPhone picker swipe failures

## Context

The first retained failure was December 17 at 11:11 p.m. Pacific during screen 05.
The [Workspaces log](2026-12-17-12-39-workspaces.md#follow-ups) recorded it, but TODO missed it.

## Decisions

Track this separately from the Join animation timeout. The picker changes the selected workspace.

## Changes

Added reproduction steps and the expected selection to TODO.md under fix.

## Verification

Checked the retained results and WorkspacesTests.swift. Five of ten runs from the first
failure failed the swipe check, including the focused rerun on December 18.

## Follow-ups

Check the gesture manually after dismissing Add workspace to distinguish app behavior
from how XCTest sends the swipe.
