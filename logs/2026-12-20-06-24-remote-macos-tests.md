# Move full test runs off the MacBook

## Context

Full test runs slow down the MacBook when other work is underway.

## Decisions

- Compare hosted macOS runners with the Mac mini on cost and reliability.
- Keep quick, one-off tests available locally.

## Changes

- Put the request first under `## fix` in `TODO.md`.

## Verification

- Confirmed the new entry comes first under `## fix`. `git diff --check -- TODO.md` passed.
