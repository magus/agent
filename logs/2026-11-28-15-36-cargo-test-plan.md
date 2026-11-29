# Cargo test plan

## Context

Running the Rust tests alone missed a failing native UI assertion.

## Decisions

Plan one Cargo command for the full suite. Keep assertions in Swift and JavaScript where
they need access to native controls or WebKit.

## Changes

Added the [test suite plan](../docs/plans/cargo-test/README.md) and linked it from TODO.

## Verification

Checked the plan against the current Makefile and verified the staged documentation links.
