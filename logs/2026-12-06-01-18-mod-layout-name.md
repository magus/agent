# mod-layout-name

## Context

The lint checks Rust files named `mod.rs`.

## Decisions

Use `mod_layout` to match the filename it checks.

## Changes

Renamed the test module and its declaration.

## Verification

The lint suite passed and reported the test under `mod_layout`.
