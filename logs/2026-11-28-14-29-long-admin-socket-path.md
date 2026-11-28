# Long local socket paths

## Context

Agent could fail to start when the runtime directory made the local socket address too long.

## Decisions

Keep the usual socket path when it fits. For long paths, use a private per-user directory and
identify the runtime directory by its filesystem and inode numbers.

## Changes

The local listener and client use the same path calculation. The copy CLI regression opens
a connection using a runtime directory longer than the socket address limit.

## Verification

Applied the staged patch to a clean copy of HEAD. The copy CLI regression passed there.
