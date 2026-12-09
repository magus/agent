export const caption_line_height = 39

export type Rect = { x: number; y: number; width: number; height: number }
type ImageInfo = { path: string; width: number; height: number }
export type Capture = {
  key: string
  platform: string
  status: "matched" | "difference" | "missing_capture"
  current: ImageInfo | null
  reference: ImageInfo | null
  diff: string | null
  summary: { count: number; total: number; regions: number[][] } | null
}
type Column = [key: string, title: string, note: string][]
type Flow = [string, string, Column[]]
export type Report = { sections: [string, Flow[]][]; captures: Record<string, Capture> }
export type Card = Rect & {
  id: string
  capture: Capture
  label: string
  note: string
  group: string
  platform: string
  frame: Rect
}
type Heading = { x: number; y: number; text: string; section: boolean }
export type ScreenState = Rect & {
  key: string
  label: string
  header_height: number
  caption_lines: string[]
  card_list: Card[]
}
type Layout = {
  bounds: Rect
  state_list: ScreenState[]
  headings: Heading[]
  panels: Rect[]
}
export type Board = Layout & { cards: Card[] }

const review_styles = {
  Error: { label: "Error", background: "bg-error", text: "text-error" },
  New: { label: "New", background: "bg-new", text: "text-new" },
  Change: { label: "Change", background: "bg-change", text: "text-change" },
} as const

export function review_style(capture: Capture) {
  if (capture.status === "missing_capture") return review_styles.Error
  if (is_new_capture(capture)) return review_styles.New
  return review_styles.Change
}

function is_new_capture(capture: Capture) {
  return capture.status === "difference" && !!capture.current && !capture.reference
}

export function board_layout(report: Report, aspect = 1.65): Board {
  const portrait = aspect < 1
  const groups: Layout[] = []
  const assigned = new Set<string>()
  for (const [title, flows] of report.sections) {
    const group = section_layout({ section: title, flows, captures: report.captures, portrait })
    if (!group.state_list.length) continue
    groups.push(group)
    for (const state of group.state_list) {
      for (const card of state.card_list) assigned.add(card.id)
    }
  }
  const other = new Map<string, Flow>()
  for (const [id, capture] of Object.entries(report.captures)) {
    if (assigned.has(id)) continue
    other.set(capture.key, [capture.key, capture.key, [[[capture.key, capture.key, ""]]]])
  }
  if (other.size)
    groups.push(
      section_layout({
        section: "Other",
        flows: [...other.values()],
        captures: report.captures,
        portrait,
      }),
    )

  // Move whole sections so the overview fits the viewport.
  const board = empty_board()
  const order = [...groups].sort((a, b) => b.bounds.height - a.bounds.height)
  let best_area = Infinity
  let best = new Map<Layout, { x: number; y: number }>()
  for (let columns = 1; columns <= groups.length; columns++) {
    const lanes = Array.from({ length: columns }, () => ({
      width: 0,
      height: 0,
      groups: [] as Layout[],
    }))
    for (const group of order) {
      const lane = lanes.reduce((a, b) => (a.height <= b.height ? a : b))
      lane.groups.push(group)
      lane.width = Math.max(lane.width, group.bounds.width)
      lane.height += group.bounds.height + 180
    }
    const width = lanes.reduce((sum, lane) => sum + lane.width + 180, -180)
    const height = Math.max(...lanes.map((lane) => lane.height)) - 180
    const area = Math.max(width / aspect, height) ** 2
    if (area >= best_area) continue
    best_area = area
    best = new Map()
    let x = 0
    for (const lane of lanes) {
      let y = 0
      for (const group of lane.groups) {
        best.set(group, { x, y })
        y += group.bounds.height + 180
      }
      x += lane.width + 180
    }
  }
  const placed_groups = [...best.entries()].sort(([, a], [, b]) => a.y - b.y || a.x - b.x)
  for (const [group, position] of placed_groups) place(board, group, position)
  return { ...board, cards: board.state_list.flatMap((state) => state.card_list) }
}

function empty_board(): Layout {
  return { bounds: { x: 0, y: 0, width: 0, height: 0 }, state_list: [], headings: [], panels: [] }
}

function place(parent: Layout, child: Layout, offset: { x: number; y: number }) {
  function shift<T extends { x: number; y: number }>(item: T) {
    return { ...item, x: item.x + offset.x, y: item.y + offset.y }
  }
  for (const state of child.state_list) {
    const card_list = state.card_list.map((card) => ({ ...shift(card), frame: shift(card.frame) }))
    parent.state_list.push({ ...shift(state), card_list })
  }
  parent.headings.push(...child.headings.map(shift))
  parent.panels.push(...child.panels.map(shift))
  parent.bounds.width = Math.max(parent.bounds.width, child.bounds.width + offset.x)
  parent.bounds.height = Math.max(parent.bounds.height, child.bounds.height + offset.y)
}

type Section = { section: string; flows: Flow[]; captures: Report["captures"]; portrait: boolean }

function section_layout(options: Section) {
  const { section, flows, captures } = options
  const group = empty_board()
  group.headings.push({ x: 0, y: 0, text: section, section: true })
  let left = 0
  let top = options.portrait ? 560 : 220
  for (const [, title, columns] of flows) {
    const flow = flow_layout(columns, captures, section + " / " + title)
    if (!flow.state_list.length) continue
    flow.panels.push(flow.bounds)
    flow.headings.push({ x: 48, y: 40, text: title, section: false })
    place(group, flow, { x: left, y: top })
    if (options.portrait) top += flow.bounds.height + 80
    else left += flow.bounds.width + 80
  }
  return group
}

function flow_layout(columns: Column[], captures: Report["captures"], group: string) {
  const flow = empty_board()
  const measure = document.createElement("canvas").getContext("2d")!
  measure.font = "30px system-ui"
  const states_by_variant = new Map<number, ScreenState[]>()
  let left = 48
  for (const column of columns) {
    let column_width = 0
    for (const [variant, [key, label, note]] of column.entries()) {
      const card_list: Card[] = []
      for (const [platform, scale] of [
        ["macos", 2],
        ["iphone", 3],
      ] as const) {
        const id = platform + "/" + key
        const capture = captures[id]
        if (!capture) continue
        const source = capture.current ?? capture.reference
        const width = (source?.width ?? 800) / scale
        const height = (source?.height ?? 600) / scale
        card_list.push({
          id,
          capture,
          label,
          note,
          group,
          platform: platform === "macos" ? "Mac" : "iPhone",
          width,
          height,
          x: 0,
          y: 0,
          frame: { x: 0, y: 0, width: width + 48, height: height + 84 },
        })
      }
      if (!card_list.length) continue

      const width = Math.max(520, ...card_list.map((card) => card.frame.width))
      let top = 0
      for (const card of card_list) {
        card.frame.x = left + (width - card.frame.width) / 2
        card.frame.y = top
        card.x = card.frame.x + 24
        card.y = top + 60
        top += card.frame.height
      }
      const caption_lines = wrap_caption(note, { measure, width: width - 48 })
      const header_height = 76 + caption_lines.length * caption_line_height
      const height = top
      const state = { key, label, header_height, caption_lines, card_list, x: left, y: 0, width, height }
      const row = states_by_variant.get(variant) ?? []
      row.push(state)
      states_by_variant.set(variant, row)
      column_width = Math.max(column_width, width)
    }
    if (column_width) left += column_width + 40
  }

  let top = 152
  for (const [, row] of [...states_by_variant].sort(([a], [b]) => a - b)) {
    const capture_offset = Math.max(...row.map((state) => state.header_height)) + 8
    for (const state of row) {
      state.y = top
      state.height += capture_offset
      flow.state_list.push(state)
      for (const card of state.card_list) {
        card.frame.y += top + capture_offset
        card.y += top + capture_offset
      }
    }
    const row_bottom = top + Math.max(...row.map((state) => state.height))
    flow.bounds.height = row_bottom + 48
    top = row_bottom + 80
  }
  flow.bounds.width = Math.max(760, left + 8)
  return flow
}

type CaptionLayout = { measure: CanvasRenderingContext2D; width: number }

function wrap_caption(text: string, layout: CaptionLayout): string[] {
  if (!text) return []
  const lines: string[] = []
  let line = ""
  for (const word of text.split(" ")) {
    const next = line ? line + " " + word : word
    if (line && layout.measure.measureText(next).width > layout.width) {
      lines.push(line)
      line = word
    } else {
      line = next
    }
  }
  lines.push(line)
  return lines
}
