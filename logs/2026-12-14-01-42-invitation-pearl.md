# Join workspace invitation pearl

## Context

Noah asked to preserve the invitation animation and sounds separately from Welcome. This is
the first feature to add when the invitation and membership screens support the full flow.

## Decisions

- Trigger each part independently. A pearl leaves after a successful copy. Agent catches it
  when the recipient opens a valid invite. It becomes the green dot only after connection.
- Keep it still during approval. Skip the landing on failure, denial, expiry, or reconnect.
  Admins have no member device row. Pair each landing sound with a light iPhone tap.

## Changes

- Linked the [plan](../docs/plans/invitation-pearl/README.md) first under features in
  [TODO.md](../TODO.md). The plan links to the storyboard, source archive, and three WAV
  files in local `.scratch/`. Only the plan stays in the docs folder.

## Verification

- Checked the Join and Workspace views and the member device row. Rebuilt the storyboard
  from the archive and matched it byte for byte. Each WAV matched all 28,800 original samples.
- The film skips the approval wait. Physical haptics remain untested.
- Verified all five scratch links and confirmed each file matches its original byte for byte.

## Follow-ups

- Add the animation in one commit when Devices, Join workspace, Workspaces, and Workspace
  support the flow. Verify the events, Reduce Motion, and landing feedback on a physical iPhone.
