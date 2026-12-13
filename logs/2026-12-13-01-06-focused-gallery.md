# focused-gallery

## Context

Run one Mac or iPhone scenario without adding capture routing for each new screen.

## Decisions

Remove the first version's mapping from screenshot paths to scenarios. A focused run
checks the registered images the scenario wrote. A full run still requires every image.

## Changes

Select scenarios in the shared list and skip empty simulator groups. Keep the published
gallery intact.

## Verification

Mac Secret key matched five images including the Admin workspace in 36 seconds.
iPhone Join matched ten images on one simulator in 63 seconds. The published report
hash stayed the same. Clippy, formatting, shell syntax and whitespace checks passed.

The first invalid-name check used an already removed test binary. The current binary
rejected the unknown name before simulator setup. A temporary Rust check verified that
stale images cannot make an empty focused run pass and a full run rejects missing images.
Skipped the full UI suite during this iteration.
