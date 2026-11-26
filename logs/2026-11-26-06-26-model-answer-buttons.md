# Answer model questions with buttons

## Context

The model needs to ask a question and receive the clicked answer as the result of its tool call.

## Decisions

- Save the question in shared history and release the model loop while it waits. Validate the
  selected label on the service. A typed message can skip an unanswered question.

## Changes

- Added show_buttons to the model tools. Mac and iPhone display the choices in chat.
- The paired client sends the selected label to the conversation service. The service saves the
  answer and the device that sent it, then resumes the model with the original tool call ID.
- Retrying the same answer succeeds. A competing choice cannot replace a saved answer.

## Verification

- All 72 Rust tests passed. The new tests reopen a saved question, race two selections, and
  check that the next model request receives exactly one tool response. They also cover invalid
  labels, duplicate clicks, and typed replies. Model replies came from a test fixture.
- The Mac UI test clicked Afternoon and displayed the returned conversation update.
- Both the signed Mac app and iPhone simulator app built. Formatting and Clippy passed.
- Eleven of twelve Mac UI cases passed on each of three runs. The existing Find-after-close case
  reopened chat with focus on the conversation list. This intermittent failure also appeared
  during the earlier file transfer checks.
