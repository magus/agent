# `AGENTS.md`

## Must read

Read `.agents/AGENTS.md` before starting work. Apply its instructions to this project's root.
If `.agents/AGENTS.md` is missing, run `git submodule update --init --recursive` first.

## Development policy

Keep reusable build products, tool caches, and worker coordination files under `.build/`.
Use dated task folders under `.scratch/` for test diagnostics, recordings, and one-off checks.
Publish the current screen gallery at `.scratch/gallery/index.html`. Before sharing it for review,
run `python3 tests/ui/screen_gallery/gallery.py check`.

Backward compatibility is not required during early development. Remove unused fields and obsolete
paths rather than preserving them for older builds. Preserve user data unless a change requires an
explicit reset. Compatibility becomes a requirement only when explicitly agreed.

## Naming

Use snake_case for project-owned functions, methods, parameters, variables, and fields.
Use PascalCase for types and React components. Preserve names required by external APIs.

## Directory organization

Keep each collection directory limited to its members and its module index. For example,
a scenarios directory contains only scenarios and the index. Put shared code in a folder
under `core/` named for its purpose. Readers should be able to identify every member by
scanning filenames.

Keep Rust module indexes in `mod.rs`. They may contain only module declarations, imports
and re-exports. Move implementations to files named after their responsibilities.
Renaming an index does not change this rule. Crate roots and implementation files that
declare only `#[cfg(test)]` companion modules are exceptions.

When using `#[path]` for a Rust module, match the module name to the filename without
`.rs`. For `mod.rs`, use the containing directory name. For example, declare
`welcome/mod.rs` as `mod welcome;` and expose `service.rs` inside it as `mod service;`.

## Product simplicity

Start with the simplest flow that serves the user's task. Reuse an existing entry point when it
fits. Before adding a screen, field, rule, or sentence, name the user need it serves. Omit it
when that need is unclear. Identify your own product assumptions before treating them as requirements.

Use Admin and Tool wherever the UI identifies workspace access. Explain what a permission does
where someone chooses it or confirms its removal.

Use the `.interaction` animation timing curve for custom UI animations unless the user requests
another curve or an accessibility requirement calls for one. In UI reviews, name what animates,
the curve and duration, and the reason for any exception.

## Tests

For everyday changes, run the smallest relevant check once. Share the result and any requested
commit proposal promptly. Use `tests/run.sh 4` for changes that need repeatability checks,
such as animation timing or test isolation.

Count four successful rounds on the same inputs. The runner retries VM startup twice. Each
time it stops, inspect the logs and any failed gallery. Fix the cause when possible. If the
evidence points to a flake, use the printed `tests/run.sh resume <batch>` command to collect
the remaining passes. Investigate recurring failures before resuming again. Report passes
and attempts. Never restart just to get a clean streak. See the [test guide](docs/tests/tests.md).

Keep a single-use fixture beside its test. If the test needs its own directory, use the same short
name for the directory and test file. For a fixture that contains a model field, append the model
and exact field name, as in `saved_conversation.conversation.entry_list.json`. Keep small examples
inline when they are easier to read there.

Before changing a gallery reference, show the original capture, new capture, and diff in the
screen gallery and get approval for the visible change. Approval of a motion recording covers
the motion. Keep the existing reference when a resting state is meant to stay identical.

## Agent app identity

Use `com.iamnoah.agent` for every Agent app build, including local tests and design reviews.
Isolate test data with disposable workspaces or simulators. Keep the app bundle ID fixed so
existing Computer Use approvals apply.

Keep two persistent iPhone simulators for this project. Use **Agent Manual** for development,
manual testing, and design reviews. For automated UI tests and screen captures, use the test
runner, which clones **Agent Test Template** and deletes the clone after the run.

Use Codex Computer Use (CUA) for quick, one-off checks of Agent.app running on the MacBook.
Leave the user's window focus alone. Run Mac UI tests, recordings, and longer automated checks
in the local macOS VM through `tests/run.sh`. Keep reusable VM images in Tart’s per-user store.

## Verify deployments

Before requesting Apple UI sign-off or reporting a client change complete, verify the MacBook
app and Agent Manual. A passing `tests/run.sh` updates both automatically. After focused
tests, use `python3 packaging/apple/install_review_apps.py` to build, install, and verify both apps.
Wait for both verification lines. Use the focused command when only deployment needs checking.

The review installer leaves the [workspace service](docs/central-service.md#startup) on the
Mac mini unchanged. When a client change needs new service behavior, check the live service.
Update it if needed and verify the feature from the review app. Check for active work before
restarting the service. A client-only change needs no service restart.

Name the target and each component updated. Verify that its running executable matches the intended
build and test the changed behavior through its normal entry point. Name any component left on an
older build.

## Mac mini SSH sign-in

For authorized work on `joah@joahs-mac-mini`, Noah grants standing approval to complete recurring
Tailscale SSH checks in Chrome. Verify the destination and open the link from the current SSH
command. Choose **Sign in with Google** and select the signed-in account `noah@iamnoah.com`
by its exact email. Do not ask again when the check expires. Ask Noah if the account is
unavailable or a personal challenge needs him, such as a phone prompt or security key.

## Ask Claude for a second opinion

Use Claude when an independent review could change a code or design decision. Open a fresh chat
in the Claude desktop app through computer use. Select Opus 5.5 and Medium in the model picker.
Give it one question and the material needed to answer it. Leave out your proposed answer so the
reviewer can form its own judgment.

- For code, share the relevant diff and intended behavior. Ask for a failing input or sequence of
  actions, the line responsible, and a test that would expose the problem.
- For a design, share the screenshot and the user's task. Ask what the reviewer would do first
  before asking for improvements.
- Read the response and verify each finding you plan to act on against the code or running app.
  Use one pass for routine reviews. Try High for a specific unresolved question, such as how a
  retry interacts with cancellation. Supply missing evidence before increasing effort.

Medium is the project default for critiques. Compare settings on past examples with known issues
before making a more expensive level routine. [Anthropic's effort guide][claude-effort]

[claude-effort]: https://platform.claude.com/docs/en/build-with-claude/effort

Example prompt to send with a screenshot of the Devices sheet:

```text
You have just opened the Devices sheet and want to connect a second Mac.
Looking only at the attached screenshot, what would you click first?
What would you expect to happen?

Identify up to three things on this screen that could lead someone to take a wrong turn.
For each, name the visible detail, explain the likely mistake, and suggest the smallest
change that would help. If the next step is clear, say so. If you need to see what happens
after a click, tell me which state to capture.
```
