# Device state in model requests

## Context

Give the model one device state object and a consistent target ID field.

## Decisions

- Place raw JSON under a state heading at the end of the instructions.
- Use `device_id` for model-facing device IDs. Copy endpoints also accept `local` and keep `device`.

## Changes

- Use `loop_host` and `available_devices` in the state object. Each request describes one loop host.
- Use `device_id` in the shell, computer, and desktop permission schemas and their handlers.

## Verification

- All 75 workspace tests passed. Parsed the state from the regenerated snapshot and verified that
  the three tools require the same device_id field shown in the state. Formatting checks passed.
