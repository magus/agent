# Reduce startup memory for long conversations

## Context

Opening a conversation created a WebKit renderer for every reply before releasing offscreen views.

## Decisions

- Give each reply a 24-point placeholder until it first enters the scroll view. Retain its measured
  height when it leaves. VoiceOver and the standalone document viewer still load content immediately.

## Changes

- MarkdownContent waits for the first visibility callback before creating a chat renderer.
- The Mac chat fixture checks that the latest reply appears in a 65-message conversation and that
  fewer than half the replies have renderers at the same time during startup.

## Verification

- Ran the same fixture before and after the change. Peak sampled renderer count fell from 33 to 4.
  Peak resident memory from macOS time -l fell from 149 MiB to 129 MiB for the app process.
  These measurements exclude WebKit subprocesses.
- All eight cases in the Mac chat review suite passed.
