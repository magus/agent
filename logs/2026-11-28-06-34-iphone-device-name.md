# iPhone device name

## Context

Agent should use the iPhone name from Settings unless a person chose a name in Agent.

## Decisions

- Use Apple's user-assigned device name entitlement only when the signing profile permits it.
- Preserve the existing local name override. The default already comes from UIDevice.current.name.

## Changes

- The iPhone signer prefers a matching profile with the device-name entitlement and includes
  that entitlement in the signature when authorized.

## Verification

- Verified the named Device Hub simulator displayed “Workspace linking” in Devices. This checks
  the name UI. Reading a physical iPhone’s Settings name still needs the Apple grant.
- At the time of the signing check, the installed profile and signed app lacked the entitlement.
- Tested the signer with sample profiles. With only an ordinary profile it omitted the
  entitlement. With both profiles installed it selected the authorized one and included the
  entitlement, even though the ordinary profile expired later.

## Follow-ups

- This log does not establish whether the developer request was submitted or approved.
  After approval, install a provisioning profile containing the entitlement for
  `com.iamnoah.agent`, rebuild, and verify the default name on a physical test iPhone.
