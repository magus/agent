# Keep Agent.app available on Mac

Let the owner choose whether Agent.app starts at login. Restore access to this Mac after a
restart or an unexpected disconnect. Show paired devices when the Mac is reachable and when
desktop control needs sign-in. The [central service](../../central-service.md#availability)
must stay available even when this Mac is off.

## What happened on the mini

Times below are Pacific on November 27, 2026. RustDesk disconnected after Noah entered the
upgrade password. He reported that reconnecting failed.

- **02:00:07.** The mini booted into macOS 27.2.1 (26B131).
- **02:01:26.** macOS queued `com.iamnoah.agent.service` in Joah's graphical session.
  The launch manager recorded `pending spawn, domain in on-demand-only mode`.
- **About 02:07.** Our first post-reboot Tailscale SSH attempt succeeded. The mini reported
  seven minutes of uptime and Joah as the console user. RustDesk's system service was present.
  We had not attempted SSH or an Agent connection earlier in the boot.
- **02:07:43–44.** After confirming Agent.app and its helper were absent, we opened RustDesk
  and ran `open "$HOME/Applications/Agent.app"` over SSH. Agent.app started at 02:07:43 and
  its desktop helper one second later. Paired capture showed the installer progress screen.
  A later capture worked with the desktop locked.
- **02:31:57.** The central service process observed at 02:45 started. macOS listed one run for
  the loaded launch job. We did not manually start the central service during the recovery.
  The available record does not establish what triggered the 02:31 launch.

This confirms a user session existed during the upgrade restart. It leaves open how that
session began, whether SSH worked before it, and what happens on an ordinary cold boot.

| Component         | What starts it today                               | What it provides                                                                       |
| ----------------- | -------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `agent service`   | A per-user launch agent with `RunAtLoad`           | Chat history, account access, model requests, and routing tools to authorized devices. |
| Agent.app         | Opening the installed Mac app                      | The Mac UI and the paired device connection that accepts tool requests.                |
| `desktop_service` | Agent.app starts and supervises its bundled helper | Screenshots, clicks, and typing in the user's graphical session.                       |

See the [central service installer](../../../src/agent/service/install.rs),
[desktop helper](../../../src/desktop_service/README.md), and
[upgrade record](../../../logs/2026-11-26-18-08-mac-mini-update.md).

## Work and acceptance tests

1. **Start Agent at login.** Add an opt-in setting using macOS login items. On the mini, turn it
   on, restart, and sign in without opening Agent. From a paired Mac, run a harmless shell command.
   Lock the mini, use Agent to enter a calculation, and verify the result in a fresh screenshot.
   Confirm the running app and helper come from the installed bundle. Turn the setting off and
   repeat sign-in to verify that the app stays closed.
2. **Check reachability before first sign-in.** Arrange local access for recovery. Record the
   mini's FileVault and network configuration. After an ordinary restart, leave it at the login
   screen. From the paired Mac, test Tailscale SSH and the paired device connection separately.
   Repeat from a cold boot. Record whether disk unlock or user sign-in
   changes each result. A locked session after login is a separate case.
3. **Choose what can start at boot.** Use those results to decide whether a system launch daemon
   can report the mini's status to an already paired device before login. Check when networking
   and the existing pairing keys become available. Preserve pairing grants, key protection, and
   the user's disk encryption settings. Keep desktop control in the signed-in user's session.
   Report which capabilities require disk unlock or sign-in wherever the service can report them.
4. **Verify the transition.** Restart with startup enabled. Check the supported pre-login behavior
   from a paired Mac, then sign in and repeat the shell and locked Calculator tests. Verify that
   only one instance of each enabled component runs. Record which executable handled each test.
5. **Recover from interruptions.** Disconnect and restore the network, wake the Mac from sleep,
   and stop the desktop helper unexpectedly. After each test, verify from a paired device that
   tools work again without reopening Agent.app. Respect an intentional quit or sign-out.
