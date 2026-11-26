# TODO

- Native UI follow-ups
  - Verify shared chat and an authorized remote tool call on a physical iPhone.
  - Verify extending text selection with touch handles on iPhone.

## fixes

- Measure and reduce long-history startup memory
  Offscreen renderers are released, but every message is still measured during initial loading.

- computer use permissions
  when permissions are missing both model and ui should show that state clearly
  have a setting page/screen where we can see the required permissions + state
  model should be able to show a button that opens this settings page
  the model and the mac ui now get the specific missing permission and the fix and Desktop Permissions… opens each System Settings pane.
  what determines when Agent appears in those System Settings lists? ideally it shows up there so the user can simply toggle it on.

- Dock is not visible in desktop service screenshots
  figure out if we can make it visible and interact with it, that would be very useful
  finding (Nov 23): in the locked mini's capture, no Dock-level window (layer 20) is in the window list
  at all, so the Dock seems to be off-screen while the session is locked. The mini doesn't auto-hide the
  Dock. Unlocked capture is untested with a visible Dock (this MacBook auto-hides it).

## features

- file transfer between devices (upload and download): see `docs/plans/file-transfer/README.md`

- allow editing the human readable names for devices we register
  defaulting to the name reported by the device is perfect, if we aren't doing that ensure we are

- simple model tool for displaying ui
  for now just show buttons that on clicking inject a tool response
  this will allow the model to propose questions and let the user click buttons to answer them

- agent meta control
  expose an API to the model to control the agent app itself
  combined with above, it could offer buttons to let the model change / open settings pages for the user etc.
  e.g. "Open computer use permissions" button that is a 'response' the model sees and then opens that specific permissions page for the user

- imagegen agent ui for inspo
  access via notch, beautiful black window that seemlessly expands out when we move mouse to notch
  simplify drastically, question everything, start as minimal as possible, it should feel like talking to the computer that has access/control to other computers too

- menu bar item to quickly see devices, active conversations, desktop service status, etc.

- display usage
  is there a way to show our usage? would it require logging or can we get metrics from openai api?
  if it requires logging/metrics we can consider the best way to do something like this so its clean + extensible to answer future usage queries
