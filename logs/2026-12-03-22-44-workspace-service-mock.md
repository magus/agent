# Shared workspace service mock

## Context

The workspace service mock lived among the Apple test drivers.

## Decisions

- Group the mock by its role under `tests/mocks/`.

## Changes

- Moved the Rust module and updated its declaration.

## Verification

- `cargo test --lib --no-run` compiled all callers.
