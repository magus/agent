# Mac mini software update check

## Context

Noah asked to see the mini's Software Update settings and available updates.

## Decisions

- Noah chose macOS 27.2.1 and authorized the upgrade without a Time Machine backup.

## Changes

- Opened Software Update on Joah's Mac mini.
- Started downloading the macOS 27.2.1 upgrade, build 26B131.
- The command-line download reached 100%. After preparation, pressing Upgrade Now through Agent
  opened the Software Update password dialog for Joah. The mini still reported macOS 15.7.5.
- After Noah entered the password, the mini restarted into macOS 27.2.1 (26B131). Reopened
  RustDesk and Agent. Paired Agent captures showed the installer progress bar and then Software
  Update Complete. SSH worked and RustDesk's app and service were running. The RustDesk client
  connection and locked desktop input on the new OS have not been verified.


## Verification

- The mini reported macOS 15.7.5 (24G624) and 94 GiB available.
- Software Update offered Sequoia 15.8.3, Safari 27.2, and macOS 27.2.1.
  Both OS updates require a restart.
- Direct helper requests failed. Two paired Agent captures succeeded while the mini was locked.
  Both showed System Settings in the menu bar with no visible settings window.
- Time Machine reported no configured destinations. There were no local Time Machine snapshots.
- Both captures listed nine layer-zero windows. The paired device advertised computer control.
  Neither check identified a Settings window or established why the images showed only wallpaper
  and the menu bar.
- Opening Calculator reproduced the same wallpaper-only capture. The running Agent and its helper
  were executing from the November 24 backup bundle. Relaunched the installed app and stopped the
  verified orphaned helper. The next paired capture showed Calculator and other windows while
  the mini remained locked. This check did not isolate restarting from changing the running build.
- Agent's graphical session identified window 2191 as System Settings. Capturing that window alone
  showed Software Update offering macOS 27.2.1 and estimating 20 minutes after download.
- At 7:35 p.m. Pacific, repeated the paired computer capture. The 1920 × 1080 JPEG showed
  Calculator, Finder, Terminal, and dialogs, and Agent reported the session was still locked.
