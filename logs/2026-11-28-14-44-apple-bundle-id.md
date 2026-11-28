# Apple bundle ID check

## Context

A review build used a different bundle ID and triggered a new Computer Use approval prompt.

## Decisions

Use the same Agent bundle ID for development, review, and release builds.

## Changes

The Apple build script checks the template’s bundle ID before writing the app’s Info.plist.

## Verification

Tested the staged bundle preparation code for Mac, iPhone, and simulator. Each accepted
`com.iamnoah.agent` and rejected a template with a different ID.
