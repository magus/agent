# device-name entitlement reply

## Context

Apple asked for the Team ID and Bundle ID before reviewing Agent’s device name request.
Noah asked how to respond and then asked to proceed with registration in his open tab.
The [original work](2026-11-28-06-34-iphone-device-name.md) does not record the submitted values.

## Decisions

- Check for an explicit App ID on the signing team before replying in the existing thread.
  The wildcard profile alone cannot confirm whether Apple has a separate entry for Agent.

## Changes

- Registered Agent as an explicit App ID with Apple’s default capabilities.
- Prepared a reply in chat. No email was sent. The app and signing profiles are unchanged.

## Verification

- The sandbox blocked local trust checks. Outside it, macOS verified the signed iPhone build
  at `.build/native/iphone/Agent.app` and decoded its embedded profile.
- The app has Team ID `78Z6KJV687` and Bundle ID `com.iamnoah.agent`. The profile allows
  `78Z6KJV687.*`.
- The signed-in portal listed XC Wildcard but no Agent entry before registration.
  After registration, team `78Z6KJV687` listed Agent with identifier `com.iamnoah.agent`.

## Follow-ups

- Reply to Apple with the verified IDs. The entitlement still needs Apple’s approval.
