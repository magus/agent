import { select } from "d3-selection"
import { zoom, zoomIdentity, type ZoomTransform } from "d3-zoom"
import { caption_line_height, review_style, type Board, type Card, type Rect, type ScreenState } from "./board_layout"
import type { CaptureImages } from "./CaptureImages"

export const mobile_viewport = window.matchMedia("(max-width: 767px), (pointer: coarse) and (max-height: 600px)")

type Options = {
  images: CaptureImages
  canvas: HTMLCanvasElement
  toolbar: HTMLElement
  board: Board
  selected: Card | null
  open: (card: Card) => void
}
type CameraMove = { timing: Animation; from: ZoomTransform; to: ZoomTransform }

export function board_camera(options: Options) {
  const { canvas, toolbar, board } = options
  const ctx = canvas.getContext("2d")!
  const surface = select(canvas)
  let transform = zoomIdentity
  let frame = 0
  let disposed = false
  let width = 0
  let height = 0
  let selected = options.selected
  let framing: "capture" | "pair" = "capture"
  const changes = board.cards.filter((card) => card.capture.status !== "matched")
  const theme = getComputedStyle(canvas)
  const new_color = theme.getPropertyValue("--color-new").trim()
  const change_color = theme.getPropertyValue("--color-change").trim()
  const marker_colors = {
    Error: theme.getPropertyValue("--color-error").trim(),
    Change: change_color,
    New: new_color,
  }
  const marker_by_card = new Map<Card, Rect>()
  let fitted = true
  let applying_fit = false
  let move: CameraMove | null = null

  function invalidate() {
    if (!frame && !disposed) frame = requestAnimationFrame(draw)
  }
  function draw() {
    frame = 0
    if (!width || !height) return
    if (move) advance_move(move)
    const ratio = canvas.width / width
    const k = transform.k
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0)
    ctx.clearRect(0, 0, width, height)
    ctx.translate(transform.x, transform.y)
    ctx.scale(k, k)
    ctx.textBaseline = "top"
    ctx.imageSmoothingQuality = "high"
    for (const panel of board.panels) {
      ctx.fillStyle = "#22262d"
      ctx.fillRect(panel.x, panel.y, panel.width, panel.height)
    }
    for (const h of board.headings) {
      const size = h.section ? Math.max(118, 12 / k) : 60
      ctx.font = `600 ${size}px system-ui`
      ctx.fillStyle = h.section ? "#e6f0ff" : "#eef0f2"
      ctx.fillText(h.text, h.x, h.y)
    }
    marker_by_card.clear()
    for (const state of board.state_list) {
      if (is_visible(state)) draw_state(state)
    }
  }

  function is_visible(rect: Rect) {
    return (
      transform.applyX(rect.x) <= width &&
      transform.applyY(rect.y) <= height &&
      transform.applyX(rect.x + rect.width) >= 0 &&
      transform.applyY(rect.y + rect.height) >= 0
    )
  }

  function draw_state(state: ScreenState) {
    const scale = transform.k
    const is_selected = selected?.capture.key === state.key
    const changed_labels = state.card_list
      .filter((card) => card.capture.status !== "matched")
      .map((card) => review_style(card.capture).label)
    const has_changes = changed_labels.length > 0
    let outline: keyof typeof marker_colors = "New"
    if (changed_labels.includes("Change")) outline = "Change"
    if (changed_labels.includes("Error")) outline = "Error"
    ctx.fillStyle = is_selected ? "#303b49" : "#2c3037"
    ctx.beginPath()
    ctx.roundRect(state.x, state.y, state.width, state.height, 18)
    ctx.fill()

    if (is_selected) {
      ctx.fillStyle = "#344e6b"
      ctx.beginPath()
      ctx.roundRect(state.x, state.y, state.width, state.header_height, [18, 18, 0, 0])
      ctx.fill()
    }
    if (has_changes || is_selected) {
      ctx.beginPath()
      ctx.roundRect(state.x, state.y, state.width, state.height, 18)
      ctx.strokeStyle = "#90baff"
      if (has_changes) ctx.strokeStyle = marker_colors[outline]
      ctx.lineWidth = 2.5 / scale
      ctx.stroke()
    }

    ctx.fillStyle = "#f5f7fa"
    ctx.font = `700 ${Math.min(48, Math.max(36, 21 / scale))}px system-ui`
    ctx.fillText(state.label, state.x + 24, state.y + 22, state.width - 48)

    ctx.font = `${Math.min(30, Math.max(23, 13 / scale))}px system-ui`
    ctx.fillStyle = "#bfcad5"
    let baseline = state.y + 74
    for (const line of state.caption_lines) {
      ctx.fillText(line, state.x + 24, baseline)
      baseline += caption_line_height
    }

    for (const card of state.card_list) {
      if (!is_visible(card.frame)) continue
      draw_capture(card)
      const label = review_style(card.capture).label
      if (card.capture.status !== "matched" && label !== outline) {
        ctx.strokeStyle = marker_colors[label]
        ctx.lineWidth = 2.5 / scale
        ctx.strokeRect(card.x, card.y, card.width, card.height)
      }
    }
  }

  function draw_capture(card: Card) {
    const scale = transform.k
    const source = card.capture.current ?? card.capture.reference
    const drawn = source && options.images.draw({
      context: ctx,
      path: source.path,
      bounds: card,
      pixel_scale: scale * (canvas.width / width),
    })
    if (!drawn) {
      ctx.fillStyle = "#37393e"
      ctx.fillRect(card.x, card.y, card.width, card.height)
    }

    const change_number = changes.indexOf(card) + 1
    const change_label = review_style(card.capture).label
    const marker_color = marker_colors[change_label]
    const overview = scale < 0.36

    const font_size = Math.min(34, Math.max(22, 12 / scale))
    ctx.font = `600 ${font_size}px system-ui`
    const badge = {
      x: card.x,
      y: card.frame.y + 4,
      width: ctx.measureText(card.platform).width + 26,
      height: 44,
    }
    const mac = card.capture.platform === "macos"
    ctx.fillStyle = mac ? "#374858" : "#494052"
    ctx.beginPath()
    ctx.roundRect(badge.x, badge.y, badge.width, badge.height, 9)
    ctx.fill()
    ctx.fillStyle = "#f2f4f8"
    ctx.textBaseline = "middle"
    ctx.fillText(card.platform, badge.x + 13, badge.y + badge.height / 2)
    ctx.textBaseline = "top"

    if (!change_number) return
    let text = `${change_label} ${change_number} ›`
    let padding = 13
    let height = badge.height
    let radius = 9

    if (overview) {
      ctx.font = `bold ${11 / scale}px system-ui`
      text = change_label === "Error" ? `Error ${change_number}` : String(change_number)
      padding = 5 / scale
      height = 16 / scale
      radius = 3 / scale
    }

    const marker = {
      x: badge.x + badge.width + 8,
      y: badge.y + (badge.height - height) / 2,
      width: ctx.measureText(text).width + padding * 2,
      height,
    }
    ctx.beginPath()
    ctx.roundRect(marker.x, marker.y, marker.width, marker.height, radius)
    ctx.fillStyle = marker_color
    ctx.fill()
    ctx.fillStyle = "#292013"
    ctx.textBaseline = "middle"
    ctx.fillText(text, marker.x + padding, marker.y + height / 2)
    ctx.textBaseline = "top"
    marker_by_card.set(card, marker)
  }

  const behavior = zoom<HTMLCanvasElement, unknown>()
    .scaleExtent([0.008, 8])
    .clickDistance(4)
    .filter((event) => (event.type === "wheel" ? event.ctrlKey || event.metaKey : !event.button))
    .on("start", (event) => {
      if (event.sourceEvent && !applying_fit) stop_move()
    })
    .on("zoom", (event) => {
      transform = event.transform
      if (event.sourceEvent && !applying_fit) {
        stop_move()
        fitted = false
      }
      invalidate()
    })
  surface.call(behavior).on("dblclick.zoom", null)
  function pan(event: WheelEvent) {
    if (event.ctrlKey || event.metaKey) return
    event.preventDefault()
    stop_move()
    fitted = false
    const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? height : 1
    surface.call(
      behavior.translateBy,
      (-event.deltaX * unit) / transform.k,
      (-event.deltaY * unit) / transform.k,
    )
  }
  canvas.addEventListener("wheel", pan, { passive: false })
  function hit(event: MouseEvent) {
    const bounds = canvas.getBoundingClientRect()
    const [x, y] = transform.invert([event.clientX - bounds.left, event.clientY - bounds.top])
    const contains = (rect: Rect) =>
      x >= rect.x && x <= rect.x + rect.width && y >= rect.y && y <= rect.y + rect.height
    for (const [card, marker] of marker_by_card) {
      if (contains(marker)) return card
    }
    return board.cards.find(contains)
  }
  function click(event: MouseEvent) {
    const card = hit(event)
    if (card) options.open(card)
  }
  function update_cursor(event: MouseEvent) {
    const card = hit(event)
    if (!card) {
      canvas.style.cursor = "grab"
      return
    }
    const changed = card.capture.status !== "matched"
    canvas.style.cursor = changed ? "pointer" : "zoom-in"
  }
  canvas.addEventListener("click", click)
  canvas.addEventListener("mousemove", update_cursor)
  function fit(card: Card | null, view: "capture" | "pair" = "pair") {
    selected = card
    framing = view
    fitted = true
    const to = fitted_transform()
    if (move && same_transform(move.to, to)) return
    stop_move()

    const reduced_motion = matchMedia("(prefers-reduced-motion: reduce)").matches
    if (reduced_motion || same_transform(transform, to)) {
      apply_fit(to)
      return
    }

    // The browser supplies the eased progress. The canvas paints the camera at each step.
    const timing = canvas.animate([], {
      duration: 400,
      easing: "cubic-bezier(0.2, 0.8, 0, 1)",
      fill: "both",
    })
    move = { timing, from: transform, to }
    invalidate()
  }

  function advance_move(current: CameraMove) {
    const { timing, from, to } = current
    const progress = timing.effect!.getComputedTiming().progress ?? 0
    if (progress === 1) {
      stop_move()
      apply_fit(to)
      return
    }

    const x = from.x + (to.x - from.x) * progress
    const y = from.y + (to.y - from.y) * progress
    const scale = from.k + (to.k - from.k) * progress
    apply_fit(zoomIdentity.translate(x, y).scale(scale))
  }

  function apply_fit(camera: ZoomTransform) {
    // D3 retains the wheel or touch event while its gesture is active.
    applying_fit = true
    surface.call(behavior.transform, camera)
    applying_fit = false
  }

  function stop_move() {
    move?.timing.cancel()
    move = null
  }

  function fitted_transform() {
    let bounds: Rect = selected?.frame ?? board.bounds
    const state = selected && board.state_list.find((item) => item.key === selected?.capture.key)
    if (state && framing === "pair") bounds = state

    const align_top = selected && mobile_viewport.matches
    if (align_top && state && selected === state.card_list[0] && framing === "capture") {
      bounds = { ...bounds, y: state.y, height: bounds.y + bounds.height - state.y }
    }
    const margin = 24
    const toolbar_bottom = toolbar.getBoundingClientRect().bottom - canvas.getBoundingClientRect().top
    const top = toolbar_bottom + (align_top ? 16 : margin)
    const available_height = Math.max(1, height - top - margin)
    const scale = Math.min(
      (width - 2 * margin) / Math.max(1, bounds.width),
      available_height / Math.max(1, bounds.height),
      3,
    )
    const center_y = top + (align_top ? bounds.height * scale : available_height) / 2
    return zoomIdentity
      .translate(width / 2, center_y)
      .scale(Math.max(0.001, scale))
      .translate(-bounds.x - bounds.width / 2, -bounds.y - bounds.height / 2)
  }
  options.images.addEventListener("load", invalidate)
  const resize = new ResizeObserver(() => {
    width = canvas.clientWidth
    height = canvas.clientHeight
    canvas.width = Math.round(width * devicePixelRatio)
    canvas.height = Math.round(height * devicePixelRatio)
    if (move) move.to = fitted_transform()
    else if (fitted) apply_fit(fitted_transform())
    invalidate()
  })
  resize.observe(canvas)
  resize.observe(toolbar, { box: "border-box" })
  return {
    fit,
    hit,
    dispose() {
      disposed = true
      stop_move()
      cancelAnimationFrame(frame)
      resize.disconnect()
      surface.on(".zoom", null)
      canvas.removeEventListener("wheel", pan)
      canvas.removeEventListener("click", click)
      canvas.removeEventListener("mousemove", update_cursor)
      options.images.removeEventListener("load", invalidate)
    },
  }
}

function same_transform(a: ZoomTransform, b: ZoomTransform) {
  return a.x === b.x && a.y === b.y && a.k === b.k
}
