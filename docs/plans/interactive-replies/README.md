# Interactive replies

Let Agent choose the clearest way to explain something or ask for a decision. Most replies
can stay text. When a few words would answer a question, make those words tappable.

This is a proposed experiment for the [always-on agent](../always-on-agent/README.md).
Mac, iPhone and iMessage share one conversation. Other [workspace clients][clients] can
keep their own interfaces.

## The first interaction

You ask Agent to build the app. Both Macs can do it and you haven't picked one.

> **Which Mac should run the build?**
>
> **MacBook Pro** · **Mac mini**

Tap **Mac mini** on iPhone. Your answer replaces the buttons on both devices.
Agent continues. You could also type “Whichever is idle after six.”

Once Messages is connected, try the same exchange in your private iMessage thread.
Agent asks “Should I build on MacBook Pro or Mac mini?” Reply “Mac mini” and check
that the app shows your answer. Ask once, wherever the conversation is active.

Ask only when the answer changes what Agent should do. If you already named the Mac,
use it. If you asked for the idle Mac, check which one is idle.

## What a tap means

- **Inspect.** Switch between **Before**, **After** and **Diff** on a Welcome screenshot.
  The view changes locally. Agent gets no message.
- **Answer.** Choose **Mac mini**. The service saves your reply and resumes Agent once.
  The choice applies to this build. It grants no new device access.
- **Open.** Choose **Open Computer Use settings** on the Mac that needs attention.
  Jump straight to the relevant section. On iPhone, show which Mac to use.
  Leave permission changes to the user in System Settings.
- **Change.** Agent could propose turning on **Open at login**. The app should show the
  device, current value and proposed change. Let the user confirm, then read back the
  result. For an [app update][updates], tie approval to the exact Mac and build.

Give the model a small set of named app actions. The app supplies their labels, checks
access and reports what happened. A button created as an answer can only send a reply.

## Build on what we have

The [previous chat UI][previous] was removed during the [workspace redesign][reset].
Two useful behaviors remain in Rust.

- [`show_buttons`][buttons] saves a question and its choices. The [agent loop][loop] stops
  while it waits. The service validates the selected label, records the sender and returns
  the answer to the original tool call. A typed message closes the choices and continues
  in the user's own words.
- [`show_desktop_permissions`][loop] checks the target device and records that Agent offered
  setup. Use that device ID to route the button to [Computer Use settings][permissions]
  on the right Mac. Check access again when the user returns.

## Choosing a framework

1. **A question.** Render the existing tool in SwiftUI. Keep the text field available.
   Send a single choice on tap and show feedback immediately. If a question allows
   several selections, let people revise them before sending once.
2. **A visual answer.** Ask “What changed in Welcome?” Show the actual captures from the
   [screen gallery][gallery]. Let the user zoom and switch images without a model call.
3. **A visual question.** Ask “Which layout should I refine?” Combine the previews with
   choices. Looking at a preview leaves the question open. Picking a direction sends one
   answer. Keep approval of screenshot references separate.

For the third example, let the model combine text, image comparisons and choices from a
small set of components. This lets it ask a new kind of question without a custom screen.
The model supplies the content and order. SwiftUI handles layout, accessibility and input.
Use saved image IDs. Keep executable code and arbitrary URLs out of button definitions.
Text can stream as it arrives. Enable choices once the service has validated and saved them.

Use the same examples to compare plain SwiftUI with two existing renderers.

- With [Vercel’s json-render for Swift][json-swift], register our comparison view and
  answer action. Check that a streamed update preserves the user's draft.
- With [Google’s A2UI adapter][a2ui-swift], try describing the same controls as data.
  Check what it takes to map a selection back to the original question.

Measure time to the first usable choice, taps to answer and corrections. Compare with
typing on iPhone. Then try a new combination, such as choosing several screenshots to
discuss. Keep plain SwiftUI unless a framework makes that easier while preserving the
text version and the same service checks.

## Design references

- [Anthropic · Seeing like an agent][ask]. Thariq Shihipar explains why asking at plan
  submission came too late and parsing Markdown lost choices. The `AskUserQuestion` tool
  lets Claude Code ask when the answer matters. See the terminal screenshot for the
  free-text option.
- [Claude Agent SDK · Clarifying questions][sdk] and [Anthropic’s preview demo][preview].
  Compare short labels, descriptions, single and multiple selections. Try the demo’s
  visual choices with two real screenshots when words alone make the decision harder.
- [OpenAI · How we built Intelligent UI in ChatGPT][openai]. Try the draft comparison and
  the two weather answers. Putting two forecasts side by side shows why it helps to let
  the model arrange components. Give each one good native defaults and preserve selections
  as the rest of a reply arrives.
- [Anthropic · Interactive visuals in conversation][visuals]. A visual can change as you
  ask follow-up questions. Keep the original evidence behind a saved decision available.
- [Vercel · Chat SDK with json-render][vercel]. Compare the incident update and deploy
  report in the [playground][playground]. Each chat app can render the same description
  differently. Borrow the [plain-text fallback][fallback] for iMessage.
- [Google · A2UI][google]. Study the restaurant booking example. A single form can collect
  related answers that otherwise take several turns. Try this for a reminder date and time.
- [Apple · Design interactive snippets][apple]. Watch the coffee order. Adjusting the
  drink, placing the order and seeing the result are three distinct moments.
- [Kazuhiro Tobita · UI Observation and Practice of AskUserQuestion][practice]. See how
  Ai Workforce sends a single choice immediately, acknowledges the tap while the agent
  resumes and uses a review table when many answers belong together.

## How to verify it

- Start a question on Mac, close the app and restart the service. Answer from iPhone.
  Race two different answers and retry the winner. Check for one saved answer and one
  continuation. A late tap should show the accepted answer.
- Send a typed correction while the choices are visible. Keep the full text and retire
  the old choices. For iMessage, match the sender, thread and pending question before
  accepting a reply. Leave unrelated messages alone. Clarify ambiguous replies.
- Try a long device name, large text, VoiceOver, a Mac keyboard and a real iPhone with
  the keyboard open. Keep choices readable and hold focus while more content arrives.
- Drop a preview or send an unknown control. Keep the question answerable in text.
  Revoke device access before a tap and verify that no operation runs on that Mac.
  Reopening history must never repeat an action.

[clients]: ../workspace-clients/README.md
[updates]: ../remote-app-updates/README.md
[previous]: ../../../logs/2026-11-26-06-26-model-answer-buttons.md
[reset]: ../../../logs/2026-12-05-19-56-bare-shell.md
[buttons]: ../../../src/agent/service/chat/answer_buttons.rs
[loop]: ../../../src/agent/service/chat/agent_loop.rs
[permissions]: ../desktop-permissions/README.md
[gallery]: ../../../tests/ui/screen_gallery/README.md
[ask]: https://claude.dev/blog/seeing-like-an-agent/
[sdk]: https://code.claude.com/docs/en/agent-sdk/user-input#handle-clarifying-questions
[preview]: https://github.com/anthropics/claude-agent-sdk-demos/tree/main/ask-user-question-previews
[openai]: https://openai.com/index/how-we-built-intelligent-ui/
[visuals]: https://claude.com/resources/articles/claude-builds-visuals
[vercel]: https://vercel.com/changelog/json-render-and-chat-sdk-agents
[playground]: https://chat-sdk-demo.json-render.dev/
[json-swift]: https://github.com/vercel-labs/json-render/blob/main/swift/JSONRender/README.md
[fallback]: https://chat-sdk.dev/docs/api/postable-message
[google]: https://developers.googleblog.com/en/introducing-a2ui-an-open-project-for-agent-driven-interfaces/
[a2ui-swift]: https://github.com/a2ui-project/a2ui/tree/main/swift/swiftui
[apple]: https://developer.apple.com/videos/play/wwdc2025/281/
[practice]: https://note.com/0b1tk/n/n45cc858e6722?hl=en
