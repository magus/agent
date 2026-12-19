# interactive-replies

## Context

Noah wants one plan for how the experimental agent can show a result, ask a question and
offer an action in the same conversation. Start with Claude Code’s answer choices and
OpenAI’s Intelligent UI article. Look for useful examples from Vercel and other teams.

## Decisions

- Keep the design and source notes together. Link the plan from the existing TODO about
  controlling Agent from chat.
- Start with the current question tool. Compare plain SwiftUI with Vercel’s json-render
  and Google’s A2UI before picking a framework.

## Changes

- Replaced the app control note in [TODO](../TODO.md) with [Interactive replies][plan].
  The plan covers native choices, text replies in the same conversation, visual comparisons
  and app actions. It links each design reference to something to try.

[plan]: ../docs/plans/interactive-replies/README.md

## Verification

- Checked how the service handles a button answer and a desktop permission offer.
- Two of four focused Rust tests failed when the sandbox blocked their local test sockets.
  All four passed with loopback access. They cover saved questions, competing answers, typed
  replies, invalid choices, permission offers and rejected pairing requests.
- Rendered the Markdown and checked the local links and 13 external sources. The new UI
  and iMessage behavior are proposals. No app or service code changed in this task.
