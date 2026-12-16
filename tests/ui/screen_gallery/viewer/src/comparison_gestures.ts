import { pixels_per_point, type Capture, type Rect } from "./board_layout"

type Point = { x: number; y: number }
export const divider_overshoot = 8
type Options = {
  canvas: HTMLCanvasElement
  capture: Capture
  can_wipe: () => boolean
  change_split: (value: number) => void
  invalidate: () => void
}

export function comparison_gestures(options: Options) {
  const { canvas, capture, invalidate } = options
  const image_width = Math.max(capture.reference?.width ?? 1, capture.current?.width ?? 1)
  const image_height = Math.max(capture.reference?.height ?? 1, capture.current?.height ?? 1)
  const pointer_by_id = new Map<number, Point>()
  let bounds: Rect = { x: 0, y: 0, width: 1, height: 1 }
  let fit_scale = 1
  let wiping = false

  function fit() {
    const width = canvas.clientWidth
    const height = canvas.clientHeight
    if (!width || !height) return
    canvas.width = Math.round(width * devicePixelRatio)
    canvas.height = Math.round(height * devicePixelRatio)
    const natural_scale = 1 / pixels_per_point[capture.platform]
    const available_scale = Math.min((width - 32) / image_width, (height - 32) / image_height)
    fit_scale = Math.max(0.001, Math.min(natural_scale, available_scale))
    bounds.width = image_width * fit_scale
    bounds.height = image_height * fit_scale
    bounds.x = (width - bounds.width) / 2
    bounds.y = (height - bounds.height) / 2
    invalidate()
  }

  function move_view(from: Point, to: Point, factor = 1) {
    const old_scale = bounds.width / image_width
    const scale = Math.max(fit_scale / 4, Math.min(old_scale * factor, fit_scale * 32))
    const ratio = scale / old_scale
    const width = image_width * scale
    const height = image_height * scale
    bounds = {
      x: Math.max(12 - width, Math.min(canvas.clientWidth - 12, to.x - (from.x - bounds.x) * ratio)),
      y: Math.max(12 - height, Math.min(canvas.clientHeight - 12, to.y - (from.y - bounds.y) * ratio)),
      width,
      height,
    }
    invalidate()
  }

  function local_point(event: MouseEvent) {
    const rect = canvas.getBoundingClientRect()
    return { x: event.clientX - rect.left, y: event.clientY - rect.top }
  }

  function touches_image(point: Point) {
    const margin = 16
    return point.x >= bounds.x - margin && point.x <= bounds.x + bounds.width + margin
      && point.y >= bounds.y - margin && point.y <= bounds.y + bounds.height + margin
  }

  function set_divider(point: Point) {
    const start = bounds.x - divider_overshoot
    const share = (point.x - start) / (bounds.width + 2 * divider_overshoot)
    options.change_split(100 * Math.min(1, Math.max(0, share)))
  }

  function down(event: PointerEvent) {
    if (event.button !== 0 && event.button !== 1) return
    const point = local_point(event)
    pointer_by_id.set(event.pointerId, point)
    canvas.setPointerCapture(event.pointerId)
    wiping = pointer_by_id.size === 1 && event.button === 0 && !event.shiftKey
      && options.can_wipe() && touches_image(point)
  }

  function move(event: PointerEvent) {
    const point = local_point(event)
    const previous = pointer_by_id.get(event.pointerId)
    if (!previous) {
      canvas.style.cursor = options.can_wipe() && touches_image(point) && !event.shiftKey ? "ew-resize" : "grab"
      return
    }
    const other = [...pointer_by_id.entries()].find(([id]) => id !== event.pointerId)?.[1]
    pointer_by_id.set(event.pointerId, point)
    if (pointer_by_id.size > 2) return
    if (other) {
      const old_distance = Math.hypot(previous.x - other.x, previous.y - other.y)
      const distance = Math.hypot(point.x - other.x, point.y - other.y)
      if (old_distance > 0 && distance > 0) {
        move_view(midpoint(previous, other), midpoint(point, other), distance / old_distance)
      }
    } else if (wiping) {
      set_divider(point)
    } else {
      move_view(previous, point)
    }
  }

  function end(event: PointerEvent) {
    if (!pointer_by_id.delete(event.pointerId)) return
    if (wiping && event.type === "pointerup") set_divider(local_point(event))
    wiping = false
  }

  function wheel(event: WheelEvent) {
    event.preventDefault()
    const point = local_point(event)
    const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? canvas.clientHeight : 1
    if (event.ctrlKey || event.metaKey || event.deltaMode !== 0) {
      move_view(point, point, Math.exp(-event.deltaY * unit * 0.01))
    } else {
      move_view(point, { x: point.x - event.deltaX, y: point.y - event.deltaY })
    }
  }

  const observer = new ResizeObserver(fit)
  observer.observe(canvas)
  const events = new AbortController()
  const listener = { signal: events.signal }
  canvas.addEventListener("pointerdown", down, listener)
  canvas.addEventListener("pointermove", move, listener)
  canvas.addEventListener("pointerup", end, listener)
  canvas.addEventListener("pointercancel", end, listener)
  canvas.addEventListener("lostpointercapture", end, listener)
  canvas.addEventListener("wheel", wheel, { ...listener, passive: false })
  canvas.addEventListener("dblclick", fit, listener)
  fit()
  return {
    bounds: () => bounds,
    dispose() {
      events.abort()
      observer.disconnect()
    },
  }
}

function midpoint(a: Point, b: Point): Point {
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }
}
