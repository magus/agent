# join-workspace

## Context

Screen 03 lets a Mac or iPhone join a workspace through an invite or a saved recovery key.

## Decisions

- Close Join when the service confirms Request access or Link device. While waiting, disable
  submission. On failure keep the preview open for another attempt and show the error toast.
- Generate a two-word default from the random workspace UUID. New records store the name.
  Older unnamed records derive the same name after restart. Preserve existing names.
- Run Mac captures on this MacBook as requested. Run the iPhone gallery separately.
- The service owns the grant attached to an invite. A key preview is read-only. Linking with the
  key grants Admin directly. Mac and iPhone can both request Tool access. Enrollment uses the roles on the invite.

## Changes

- Connect Welcome and registered invite URLs to Join. Both platforms preview the name and roles,
  clear the credential on a method switch, and allow retry after a service failure.
- Use a smaller, secondary label above the credential field for both “Invite link” and “Secret key”.
  Verification hides the field and method switch. The title becomes “Join <workspace name>” with
  the granted badges directly below. Regular body text below the heading explains whether approval is required. To start again,
  go back or open another invite. Invalid invites leave Request access disabled. A failed lookup
  shows the “Failed to load workspace” toast.
- Let an Admin issue an invite per role combination. Resolve that invite during approval requests.
  Keep the existing request deadline, approval queue and key recovery behavior.
- Add platform gallery tests with an isolated workspace. Drop preview and enrollment replies in
  the fixture to check the error toasts, reopening an invite, and resubmitting an access request.

- Group Join captures into invite, secret key, and lookup failure rows. Show partial input on
  both paths, a no-role invite, and Admin recovery. An unknown key keeps Link device disabled.

## Verification

- The iPhone Tool invite check now expects an enabled Request access button. The focused Mac and iPhone checks exercised this behavior.

- Lint and seven workspace service tests passed. The tests cover access, approval, recovery,
  and stable names after restart.
- Verified both installed builds on the MacBook and Agent Manual.
- Both platform drivers exercised Join with an isolated service. The Mac driver types into
  the focused field so the test follows the app’s normal input and validation path.
- Tested a malformed invite, opening a second link after verification, and using Back to start
  again. The iPhone test checks that verified invites and keys have no edit or method-switch
  controls. A dropped preview reply shows a toast. A dropped access request can be resubmitted.
- Restored “Keep this key private.” The Secret key title remains a separate visual change.

- Updated the UI checks to expect dismissal on success and removed the two confirmation captures.
  Both platform interaction checks passed in the December 10 full run. The suite exited 1 on
  screenshot comparisons. All 14 new Join images and five changed Secret key images await
  review. A later focused run published the revised three-row gallery with all 18 Join images.
  The latest focused run verified the “Join Studio” title and both approval notes on Mac and
  iPhone. All 18 Join captures were published and the gallery passed its freshness check.

- Present the whole Join flow in a native sheet. Join uses the window’s toast presenter.
  Toasts stay above the sheet, in their usual window position. Align the title, note, and action. On iPhone,
  the sheet measures the form and fits its height during entry and after lookup. Both platforms
  leave an extra 8 points above and below the credential field. The secure field displays masking
  dots when editing ends. The gallery has no explanatory caption.

- Verified the partial-link iPhone capture with the keyboard open and Welcome visible above
  the fitted sheet. The Mac and iPhone Join interaction checks completed. The refreshed gallery
  passed its freshness check. Screenshot comparisons await reference approval.

- A failed preview ends editing and keeps the credential available for correction. The iPhone
  check waits for keyboard dismissal and verifies the key field returns within 2 points of its
  initial position before capturing the error toast.

- Add “Link device failed” to the secret key row on both platforms. The fixture drops the
  first link reply after the service handles it. Each driver captures the toast and retries
  from the resolved workspace sheet. Both retries succeeded. The gallery freshness check passed
  after publishing 32 captures. The Mac and iPhone “Link device failed” captures were approved and saved as references.

- Screen 03 was approved. Saved all 20 Join references and regenerated the gallery from the
  reviewed captures. All 32 entries match.

## Follow-ups

- Return to the workspace picker once screen 05 is available and issue links from Devices in screen 07.
- Update the shared service on its host before testing real invite previews across devices.
