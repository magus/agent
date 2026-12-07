# protocol endpoint

## Context

The app used a type named `Device` for the workspace service's connection details.

## Decisions

Use `protocol::Endpoint` for a network address, name, and public certificate. Keep device names
on pairing and workspace fields that refer to an actual device.

## Changes

Move the shared type and its certificate fingerprint into the protocol module.

## Verification

A protocol test round-tripped the existing JSON fields and checked the ID against a known
SHA-256 digest. The pairing persistence and workspace isolation tests, formatting, and Clippy passed.
