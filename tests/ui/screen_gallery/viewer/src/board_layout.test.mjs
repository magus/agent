import assert from "node:assert/strict"
import test from "node:test"
import { board_layout } from "./board_layout.ts"

test("each state keeps its Mac and iPhone together, including Startup error", () => {
  const states = [
    ["onboarding/first_launch", "First launch", ""],
    ["startup/error", "Startup error", ""],
  ]
  const captures = {}
  for (const [key] of states) {
    for (const platform of ["macos", "iphone"]) {
      const width = platform === "macos" ? 2000 : 1170
      const height = platform === "macos" ? 1480 : 2532
      const id = platform + "/" + key
      captures[id] = { platform, key, status: "matched", current: { path: id, width, height } }
    }
  }

  // These states have no captions, so the layout does not measure text.
  globalThis.document = { createElement: () => ({ getContext: () => ({}) }) }
  const report = { sections: [["Workspace", [["onboarding", "Set up a workspace", [states]]]]], captures }
  const board = board_layout(report)
  assert.deepEqual(board.state_list.map((state) => state.label), ["First launch", "Startup error"])
  for (const state of board.state_list) {
    const [mac, iphone] = state.card_list
    assert.equal(mac.id, "macos/" + state.key)
    assert.equal(iphone.id, "iphone/" + state.key)
    assert.equal(mac.frame.y + mac.frame.height, iphone.frame.y)
    for (const card of state.card_list) {
      assert.equal(card.x + card.width / 2, state.x + state.width / 2)
      assert.ok(card.y > state.y && card.y + card.height < state.y + state.height)
      assert.ok(card.x >= state.x && card.x + card.width <= state.x + state.width)
    }
  }
  const [first_launch, startup_error] = board.state_list
  assert.ok(startup_error.y > first_launch.y + first_launch.height)
})

test("the static icon sits beside the live iPhone below the same Mac", () => {
  globalThis.document = { createElement: () => ({ getContext: () => ({}) }) }
  const column = [["invite", "Invite link", ""], ["invite_static", "Static icon", ""]]
  const flow = ["join", "Join workspace", [column]]
  const captures = {}
  for (const id of ["macos/invite", "iphone/invite", "iphone/invite_static"]) {
    const [platform, key] = id.split("/")
    const width = platform === "macos" ? 2000 : 1170
    const height = platform === "macos" ? 1480 : 2532
    captures[id] = { platform, key, status: "matched", current: { path: id, width, height } }
  }

  const board = board_layout({ sections: [["Agent", [flow]]], captures })
  assert.equal(board.state_list.length, 1)
  const [mac, live, still] = board.cards
  assert.equal(mac.frame.y + mac.frame.height, live.frame.y)
  assert.equal(live.y, still.y)
  assert.equal(live.frame.x + live.frame.width, still.frame.x)
  assert.equal(live.x + still.x + still.width, 2 * mac.x + mac.width)
  assert.equal(still.state_key, live.state_key)
  assert.equal(still.id, "iphone/invite_static")
})

test("navigation reads each row across before visiting the next row", () => {
  globalThis.document = { createElement: () => ({ getContext: () => ({}) }) }
  const columns = [["First launch", "Startup error"], ["Link workspace", "Save key"], ["Use key"]]
  const captures = {}
  const state_columns = columns.map((column) => {
    return column.map((key) => {
      captures["macos/" + key] = { key, platform: "macos", status: "difference" }
      return [key, key, ""]
    })
  })
  const flow = ["setup", "Set up a workspace", state_columns]
  const report = { sections: [["Workspace", [flow]]], captures }
  const expected = ["First launch", "Link workspace", "Use key", "Startup error", "Save key"]

  const board = board_layout(report)
  assert.deepEqual(board.state_list.map((state) => state.key), expected)
  assert.deepEqual(board.cards.map((card) => card.capture.key), expected)
})
