# TODO

- Native UI follow-ups
  - Verify shared chat and an authorized remote tool call on a physical iPhone.
  - On a Mac where Agent has never requested desktop access, confirm Request Access lists Agent
    in each macOS privacy pane.
  - Verify extending text selection with touch handles on iPhone.

- [Run the full test suite through Cargo](docs/plans/cargo-test/README.md).

## features

- [Workspace files](docs/plans/file-transfer/README.md#proposed-workspace-files): upload on one
  device and download later on another, including saving to Files on iPhone.

- [Start Agent automatically after a Mac restart](docs/plans/mac-startup/README.md).
  Test reachability before sign-in and desktop control after login.

- agent meta control
  expose an API to the model to control the agent app itself
  combined with chat answer buttons, it could offer buttons to let the model change / open settings pages for the user etc.
  e.g. "Open computer use permissions" button that is a 'response' the model sees and then opens that specific permissions page for the user

- imagegen agent ui for inspo
  access via notch, beautiful black window that seemlessly expands out when we move mouse to notch
  simplify drastically, question everything, start as minimal as possible, it should feel like talking to the computer that has access/control to other computers too

- menu bar item to quickly see devices, active conversations, desktop service status, etc.

- display usage
  is there a way to show our usage? would it require logging or can we get metrics from openai api?
  if it requires logging/metrics we can consider the best way to do something like this so its clean + extensible to answer future usage queries
