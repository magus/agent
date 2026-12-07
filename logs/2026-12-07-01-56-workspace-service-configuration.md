# workspace service configuration

## Context

A build could omit the workspace service address and still install successfully.

## Decisions

Ship the address and pinned public certificate with the client. Keep the loopback override
so tests can use their own service.

## Changes

Removed the optional packaging argument. The native bridge gives the chat client its configured
service at startup. Tool requests use that service, and the isolation test supplies its own.

## Verification

The MacBook and Agent Manual previews both connected using the built-in address and certificate.
The staged source passed `cargo check --tests --locked --offline` without the pending Welcome edits.
