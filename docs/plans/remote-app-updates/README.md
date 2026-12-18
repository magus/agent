# Remote app updates

Update Agent.app on a paired Mac without SSH. If the new build fails, the Mac should restore
the previous build on its own.

The hard part is the restart. Agent.app handles the connection that delivers the update.
Quitting the app closes that connection. If the new build never starts, the other Mac has
no way to send a recovery command.

## Proposed update flow

1. **Authorize the update.** Require explicit approval for the target Mac and build. A
   conversation’s permission to run tools on that Mac does not authorize an app update.
2. **Check the build.** Use [file transfer](../file-transfer/README.md) to copy the new app
   to a temporary location on the target Mac. Verify its signature and expected signing
   identity before touching the installed app.
3. **Replace the app.** Start an updater on the target Mac that keeps running when Agent.app
   quits. Have it save the previous build, install the new one, and launch it.
4. **Check the running app.** Verify locally that the expected app and desktop helper started
   and that Agent can accept paired requests. If the check fails or times out, restore and
   launch the previous build.
5. **Report the result.** When the other Mac reconnects, tell it which build is running and
   whether the updater had to restore the previous one.

If neither build starts, recovery requires SSH or local access. Updating the
[workspace service](../../central-service.md) and [starting Agent at login](../mac-startup/README.md)
are separate tasks.

## Open questions

- Who can approve an update, and how does the target Mac verify that approval?
- How long should the updater wait for the new app to respond? A network outage alone
  does not tell us whether the app failed.

## How to verify it

Run these checks with SSH disabled and without touching the target Mac during the update.

- Send an unapproved update and a build signed by the wrong identity in separate tests.
  Both must leave the running app unchanged.
- Install a valid build. Reconnect, confirm the app and helper are running from the new
  bundle, and run a paired command.
- Install a test build that fails to start. Reconnect and run the same check on the
  restored build. Confirm the updater reports the failed update.
- After both a successful update and a restore, verify that device grants, credentials,
  macOS permissions, history, and request IDs are intact.
