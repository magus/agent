# Why Agent runs its UI tests in the local VM

December 22, 2026 · MacBook and Mac mini trial

**Keep the [local VM][guide].** The MacBook finished a full run in 3 min 25 s during
the comparison. The mini took 11 min 20 s per round and required a second runner.
We removed that prototype. The local suite then passed in 3 min 41 s with the same
test cases, image checks and app builds. It needs no connection to the mini.

- Use `tests/run.sh non-ui` for fast feedback while working. It passed 130 tests in
  10 seconds in one warm run. It leaves the desktop, simulators and review apps alone.
- Use `tests/run.sh iphone join_workspace` or `tests/run.sh mac welcome` to check
  one scenario in the VM.
- Use `tests/run.sh` for the full suite when the MacBook has capacity. Use
  `tests/run.sh 4` to check repeatability for gallery review.

## Where the extra time went

| Warm build caches                          |     MacBook |     Mac mini trial |
| ------------------------------------------ | ----------: | -----------------: |
| Time for one round, before review installs |  3 min 24 s | 11 min 20 s median |
| Mac UI group                               |       185 s |       173 s median |
| iPhone UI group                            |       159 s |       308 s median |
| Active iPhone simulators                   |           2 |                  1 |
| UI groups                                  | In parallel |      One at a time |
| Average total CPU use on the MacBook       |         26% |                 3% |

The MacBook [resumes a disposable VM][host] with eight cores and 16 GiB of memory.
Both platforms run together. The mini has 16 GiB total and also runs the live
[workspace service][service]. The mini reported memory pressure with an 8 GiB VM.
With 7 GiB, running the platforms together still took 9 min 20 s and failed two
iPhone tests. We ran one platform at a time in fresh 7 GiB VMs with six cores.

The test groups alone took **7 min 52 s to 8 min 11 s** in sequence. Starting the
VMs and waiting for them to settle added 2 min 27 s to 3 min 14 s. Uploading the
signed apps and tests took 6–7 seconds. Faster transfers would make little difference.
The remote path also needed job locking, recovery after disconnects, storage and
memory checks, and a second VM image to maintain.

The mini took 681, 654, 678 and 698 seconds in the final batch. All four rounds
passed the same 130 non-UI checks, 14 Mac tests, 12 iPhone tests and 73 image
comparisons as the local run. Both executable hashes matched. The batch took
45 min 13 s including setup and review installs. The Mac update test runs separately.
The MacBook built with Xcode 27.3. Both VMs used Xcode 27.2 and iOS 26.5.

Moving the work reduced CPU use on the MacBook. Every five seconds we sampled total
CPU across all 18 cores, including other apps. In a separate busy batch, 121 samples
showed at least 70% use. The runner used less than 0.1% in 117 of them. Local checks
still slowed from 20 to 59 seconds. The remote tests continued and eventually failed
an image comparison. These trials cannot establish a long-term failure rate.

### Why the mini needed a VM

The mini's only login had Agent open on a locked 1920 × 1080 display at 1×. The
[Mac tests][mac-capture] control the app and clipboard. They need a [2× display][display]
and a private desktop. A [virtual display][sharing] alone would still share the live
app and clipboard. The [iPhone runner][phone] also checks that it runs in a VM.

The mini started a VM while locked, but macOS denied permission to save a running
snapshot. We kept the screen locked. The trial used a stopped VM and [Tart 2.43.0][density]
with [display density][hidpi] set to `2880x1800px@144`. No extra account was needed.

## What caused the failures?

I reviewed the saved logs for December 19–21, Pacific time. Twelve invocations left 19 rounds
with a `run-*/vm.log` in dated test folders. A four-run command contributes one round for
each attempt it actually started. This excludes focused runs and stops before logging began.

| Outcome of both UI groups           | Full suite | Gallery only |
| ----------------------------------- | ---------: | -----------: |
| Both passed                         |         10 |            2 |
| Only image comparisons failed       |          1 |            2 |
| UI assertions failed                |          1 |            1 |
| Desktop check stopped the run       |          0 |            1 |
| Xcode version check stopped the run |          0 |            1 |
| Total rounds                        |         12 |            7 |

All 12 non-UI groups passed. I counted each round once, by what ended it. The interrupted
gallery also had UI failures. Two comparison failures included [new Devices screens][devices]
awaiting approval. The gallery changed from 64 to 103 to 73 images. **These counts cannot
estimate the failure rate of today’s build.**

### What the MacBook load explains

- The [desktop monitor][monitor] cancels a run if WindowServer takes over 350 ms to
  list windows. In the [December 13 experiments][bench], all four cancellations in 221
  full commands ranked among the seven highest in average CPU use.
- On [December 19][join], consecutive rounds with the same Mac executable took 181
  and 317 seconds in the VM. The first passed. Eight UI cases failed in the second.
- On [December 20][refresh], the same invite capture took 0.86 and 23.35 seconds with
  the same signed app. The slower run overlapped browser tests in another project.
  Two chats reported high system audio CPU use around the same time. The records
  show overlap but cannot identify a single cause.
- In the [December 16 experiments][tahoe], the median peak window query was 13.3 ms
  on 47 passes and 12.7 ms on 12 test or comparison failures. A responsive desktop
  can still have failures inside the VM.

### Fixes that help either Mac

- Four pixels on the top edge of **Remove Admin access** changed on both machines.
  In a longer replay, five of 18 first frames failed and all 108 later frames passed.
  Two unchanged seconds still missed a later redraw. One replay first showed the
  expected shade at 3.07 seconds. The iPhone test now requires six unchanged seconds
  on just those two screens, long enough to cover a normal five-second list refresh.
  The approved images and comparison limits are unchanged.
- A missed tap left Admin off. With no changes to save, [the app][review-edit] closed
  the editor. The test then waited for a save error that [the test service][grant-admin]
  only returns when granting Admin. On the same app build in iPhone Simulator, 50 ms
  taps missed twice in 12 attempts on the mini and three times in 24 attempts on the
  MacBook. All five misses still showed Admin off after 450 ms. All 36 presses at
  150 ms worked in that trial, but a later full run left Tool on.
- XCTest exposes both the whole row and the switch inside it. Quick taps on the
  switch worked 32 times in one open row, then missed when changing rows. The
  iPhone test now presses the open side of the switch itself for 300 ms. The
  editor test checks each value before saving and checks which permissions the
  confirmation names. It never retries a missed press.
  Noah tried quick taps on an iPhone 18 Pro with iOS 27.0.1, using steps that
  included changing rows, and saw no misses. We have only seen them in Simulator.
- The Settings recording showed the iOS typing tutorial covering the keyboard.
  The test now dismisses it when it appears. We saw the tutorial again in the final
  batch and verified that the test passed. Settings also waits for the name field
  to clear before checking Save.

## Effect on the workspace service

We asked the existing service to list devices every five seconds and retained only
the timings and status. The measurement includes launching the client. With no
test VM running, all 48 calls succeeded and 95% took at most 23.4 ms.

During the final four rounds all 540 calls succeeded. The median was 9.9 ms, 95%
took at most 22 ms and the slowest took 37.2 ms. The service process stayed the same.
The physical mini reported normal memory pressure and its swap usage stayed flat.
The lowest free space reading was 29.68 GiB. This check covers one read operation.
It cannot predict response times under a heavier workspace workload.

## Storage on the mini

Removing the stopped `agent-mini-ready` VM and its private Tart installation freed
49.1 GiB on the mini. Free space rose from 34.3 to 83.4 GiB in its 228 GiB APFS
container. The workspace service answered before and after cleanup without restarting.
We left pre-existing files, applications and settings alone.

The initial VM transfer took 62 min 44 s. During the trial, the temporary clones used
about 2 GiB beyond the stopped image. The workspace service data used 17 MiB.
The system volume used 12.8 GiB. Startup and recovery volumes used another 10.4 GiB.
macOS used 2 GiB for swap files. The Data volume used about 172 GiB. We could measure
75 GiB in user folders including the VM, 24 GiB in system downloads, 12 GiB in apps
and about 10 GiB in other directories.

| Measured area           |      Size | What to check before cleanup                                                                |
| ----------------------- | --------: | ------------------------------------------------------------------------------------------- |
| November Agent builds   |  2.39 GiB | Old app copies and archives. The running app uses a different path.                         |
| Trash                   |  3.75 GiB | Review the contents before permanent deletion.                                              |
| pnpm package stores     |  2.79 GiB | [Prune unused packages][pnpm] only. Future installs may need to download them again.        |
| ChatGPT updater         |  4.15 GiB | Leave it alone. Two staged builds are newer than the installed app. The updater is running. |
| Apple generative models | 18.63 GiB | Leave [system-managed models][models] to macOS. Their size can change after an update.      |
| iMovie and GarageBand   |  4.79 GiB | Optional apps. Check whether anyone uses them before uninstalling.                          |

The old builds are in `~/Library/Caches/Agent` (1.27 GiB) and 16 folders matching
`~/Library/Caches/AgentWorkspaceBuild-2026112*` (1.12 GiB). The latter contain an
app each and date from November 27–28. No process in the current account had files
open in either group during the check. The package stores are in `~/Library/pnpm/store`.

These are folder sizes. They do not predict how many disk blocks deletion would release.
APFS can share blocks across files. The login could not read some system paths. About
52 GiB of Data volume usage could not be assigned to readable folders. There were 175
unreadable paths under `/private/var` alone. Open files already deleted by this account
accounted for about 0.05 GiB. There were no Data volume snapshots. The system volume had
one non-purgeable macOS snapshot. Do not count the unexplained space as available.

## What the paid alternatives cost

We skipped the rental. [Scaleway][scw-tart] documents how to run Tart. Its
16 GB M4 has the same memory and storage as our mini. If we need to test whether
more memory helps, the 32 GB model costs €6.96 for the [24-hour minimum][scw-faq]
before tax. The 8 GB M1 leaves little room for macOS with a 7 GiB guest.

| Option                      | Listed cost                       | Fit for this suite                                                            |
| --------------------------- | --------------------------------- | ----------------------------------------------------------------------------- |
| [Scaleway M2-M][scw-price]  | €4.08 per 24 hours or €115/month  | 16 GB, 256 GB. Fewer CPU cores than our M4.                                   |
| [Scaleway M4-S][scw-price]  | €5.28 per 24 hours or €149/month  | 16 GB, 256 GB. Useful only if we need a second Mac.                           |
| [Scaleway M4-M][scw-price]  | €0.29/hour or €199/month          | Dedicated M4, 32 GB, 1 TB in Paris.                                           |
| [Scaleway M4-XL][scw-price] | €11.76 per 24 hours               | Dedicated M4 Pro, 64 GB. Try if the M4 struggles.                             |
| [Second local mini][apple]  | $1,189 once                       | Refurbished M4, 32 GB, 512 GB. Stock varies.                                  |
| [MacStadium][stadium]       | Request a monthly quote           | Ask for a dedicated Mac with 32 GB in [Las Vegas][locations] for a US option. |
| [Amazon EC2 Mac][aws]       | [From $1.97/hour][aws-price]      | M4 Pro, 48 GiB. At least $47.28 for 24 hours plus storage.                    |
| [Bitrise RDE][rde]          | [Pro Tier 1, $40/month][rde-cost] | 12 virtual CPUs, 28 GB. Includes 480 macOS minutes.                           |
| [GitHub Actions][gh-price]  | $0.062/minute                     | Standard hosted Mac. Useful for separate checks.                              |
| [Buildkite][bk-price]       | $0.12/minute plus plan            | M4 Medium. Requires Pro or Enterprise.                                        |

At the [December 21 exchange rate][ecb], €199 was about $213. The refurbished mini costs
about **5.6 months** of that rental, before tax, power, maintenance and resale. We have
not benchmarked any of these providers with Agent.

Use [hourly billing][scw-start] for a rental trial. [Scaleway bills until deletion][scw-faq],
even when stopped. Select deletion after 24 hours and copy results out first. Allow about
an extra hour for a nondefault macOS version. Twenty separate M4-M days would cost €139.20
and require 20 setups. The [monthly plan][scw-month] keeps the machine ready and renews
automatically.

**Why rent a physical Mac?** [Tart][tart] cannot run our macOS VM inside another macOS VM.
[GitHub][gh-host] confirms this limit on its hosted Macs. [Buildkite][bk-host] does not
accept custom macOS base images. We could run directly on a provider’s VM if we can match
the display and simulators and reset them between runs.

Bitrise offers [SSH and a desktop][rde-desktop] and a [14-day trial][rde-cost] with eight
macOS hours. At $0.0576 per extra minute, 200 rounds at five billable minutes each would
cost about $70 a month on Pro Tier 1. Setup and idle time could raise that bill.

[host]: ../../tests/ui/vm/host.sh
[display]: ../../tests/ui/vm/vm_require_desktop.swift
[phone]: ../../tests/apple/iphone/simulator.rs
[mac-capture]: ../../tests/ui/screen_gallery/core/xctest/macos/ScreenCapture.swift
[monitor]: ../../tests/core/monitor_host.py
[guide]: tests.md
[service]: ../central-service.md#startup
[bench]: ../../logs/2026-12-13-01-10-xctest-profile.md
[tahoe]: ../../logs/2026-12-16-02-18-tahoe-gallery.md
[join]: ../../logs/2026-12-19-00-43-iphone-join-resume.md
[refresh]: ../../logs/2026-12-20-05-40-refresh-gallery.md
[devices]: ../../logs/2026-12-20-06-46-workspace-devices.md
[review-edit]: ../../src/clients/apple/shared/screens/devices/Devices.swift
[grant-admin]: ../../tests/ui/screen_gallery/screens/agent/devices/service.rs
[sharing]: https://support.apple.com/guide/mac-help/mchl1883115d/mac
[scw-price]: https://www.scaleway.com/en/pricing/apple-silicon/
[scw-start]: https://www.scaleway.com/en/docs/apple-silicon/quickstart/
[scw-faq]: https://www.scaleway.com/en/docs/apple-silicon/faq/
[scw-month]: https://www.scaleway.com/en/docs/apple-silicon/configuration/manage-commitment-plan/
[scw-tart]: https://www.scaleway.com/en/docs/tutorials/run-manage-linux-vm-on-apple-silicon-tart/
[apple]: https://www.apple.com/shop/product/g1cf2ll/a/refurbished-mac-mini-apple-m4-chip-with-10-core-cpu-and-10-core-gpu-gigabit-ethernet
[ecb]: https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/eurofxref-graph-usd.en.html
[stadium]: https://macstadium.com/pricing
[locations]: https://macstadium.com/datacenters
[aws]: https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-mac-instances.html
[aws-price]: https://instances.vantage.sh/aws/ec2/mac-m4pro.metal
[rde]: https://bitrise.io/platform/remote-dev-environments
[rde-cost]: https://bitrise.io/pricing
[rde-desktop]: https://docs.bitrise.io/en/bitrise-rde/rde-options/connecting-to-a-session
[gh-price]: https://docs.github.com/en/billing/reference/actions-runner-pricing
[gh-host]: https://docs.github.com/en/actions/reference/runners/github-hosted-runners
[bk-price]: https://buildkite.com/platform/pipelines/hosting-options/mac-hosted-agents/
[bk-host]: https://buildkite.com/docs/agent/buildkite-hosted/macos
[tart]: https://tart.run/faq/
[density]: https://github.com/openai/tart/releases/tag/2.43.0
[hidpi]: https://github.com/openai/tart/blob/2.43.0/docs/faq.md#hidpi-retina-display-on-a-host-without-a-retina-screen
[pnpm]: https://pnpm.io/cli/store#prune
[models]: https://support.apple.com/en-us/121115
