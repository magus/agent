# Build the Mac gallery driver in Rust

## Context

The Mac runner called Python to compile the Swift UI tests. The iPhone runner also referred to
the Mac module because it needed a temporary directory.

## Decisions

Keep the driver build beside the Mac cases. Share the temporary directory across gallery tests.

## Changes

Rust discovers the Swift cases and calls swiftc directly. The Mac app launcher owns the process.

## Verification

Compiled the Mac driver with all six Swift cases. The gallery freshness test and formatting
checks passed. The UI suite was not run.
