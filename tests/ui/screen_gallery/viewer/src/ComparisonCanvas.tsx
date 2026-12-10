import { useEffectEvent, useLayoutEffect, useRef } from "react"
import type { Capture, Rect } from "./board_layout"
import { ComparisonLabels } from "./ComparisonLabels"
import { comparison_gestures, divider_overshoot } from "./comparison_gestures"

type Props = {
  capture: Capture
  split: number
  on_split: (value: number) => void
  show_diff: boolean
  show_markers: boolean
}

export function ComparisonCanvas(props: Props) {
  const canvas_ref = useRef<HTMLCanvasElement>(null)
  const labels = useRef<HTMLDivElement>(null)
  const palette = useRef({ before: "", after: "" })
  const redraw = useRef<() => void>(() => {})
  const { capture } = props
  const comparing = Boolean(capture.reference && capture.current && !props.show_diff)
  const can_wipe = useEffectEvent(() => comparing)
  const change_split = useEffectEvent((value: number) => props.on_split(value))

  const paint = useEffectEvent((ctx: CanvasRenderingContext2D, rect: Rect, images: Map<string, HTMLImageElement>) => {
    const { x, y, width, height } = rect
    const divider_x = x - divider_overshoot + (width + 2 * divider_overshoot) * props.split / 100
    const edge = Math.max(x, Math.min(x + width, divider_x))
    const scale = width / Math.max(capture.reference?.width ?? 1, capture.current?.width ?? 1)
    ctx.clearRect(0, 0, ctx.canvas.clientWidth, ctx.canvas.clientHeight)

    function draw(path: string | undefined, left: number, right: number) {
      const image = path && images.get(path)
      if (!image || !image.naturalWidth || !image.complete || right <= left) return
      ctx.save()
      ctx.beginPath()
      ctx.rect(left, y, right - left, height)
      ctx.clip()
      ctx.drawImage(image, x, y, image.naturalWidth * scale, image.naturalHeight * scale)
      ctx.restore()
    }

    if (props.show_diff && capture.diff) {
      draw(capture.diff, x, x + width)
    } else {
      draw(capture.reference?.path, x, comparing ? edge : x + width)
      draw(capture.current?.path, comparing ? edge : x, x + width)
    }

    if (props.show_markers) {
      ctx.lineWidth = 2
      ctx.strokeStyle = "#f6339a"
      for (const [left, top, w, h] of capture.summary?.regions ?? []) {
        const marker_width = Math.max(12, w * scale)
        const marker_height = Math.max(12, h * scale)
        ctx.strokeRect(
          x + (left + w / 2) * scale - marker_width / 2,
          y + (top + h / 2) * scale - marker_height / 2,
          marker_width,
          marker_height,
        )
      }
    }

    if (!comparing || y + height <= 0) return
    const guide_y = Math.max(0, y - 3)
    if (labels.current) {
      const left = Math.max(0, x)
      const right = Math.min(ctx.canvas.clientWidth, x + width)
      const visible_width = Math.max(1, right - left)
      const before_share = Math.max(0, Math.min(1, (edge - left) / visible_width))
      labels.current.style.left = `${left}px`
      labels.current.style.width = `${visible_width}px`
      labels.current.style.top = `${guide_y - 4}px`
      labels.current.style.setProperty("--before-share", String(before_share))
    }
    ctx.fillStyle = palette.current.before
    ctx.fillRect(x, guide_y, edge - x, 2)
    ctx.fillStyle = palette.current.after
    ctx.fillRect(edge, guide_y, x + width - edge, 2)

    ctx.fillStyle = "white"
    ctx.fillRect(divider_x - 0.5, y, 1, height)
    const middle = (Math.max(y, 0) + Math.min(y + height, ctx.canvas.clientHeight)) / 2
    ctx.beginPath()
    ctx.arc(divider_x, middle, 11, 0, 2 * Math.PI)
    ctx.fillStyle = "#25272a"
    ctx.fill()
    ctx.lineWidth = 1
    ctx.strokeStyle = "#abb0b8"
    ctx.stroke()
    ctx.fillStyle = "white"
    ctx.textAlign = "center"
    ctx.textBaseline = "middle"
    ctx.font = "14px system-ui"
    ctx.fillText("↔", divider_x, middle)
  })

  useLayoutEffect(() => {
    const canvas = canvas_ref.current!
    const ctx = canvas.getContext("2d")!
    const style = getComputedStyle(canvas)
    palette.current = { before: style.getPropertyValue("--color-before"), after: style.getPropertyValue("--color-after") }
    const images = new Map<string, HTMLImageElement>()
    let frame = 0
    function invalidate() {
      if (frame) return
      frame = requestAnimationFrame(() => {
        frame = 0
        if (!canvas.clientWidth || !canvas.clientHeight) return
        ctx.setTransform(canvas.width / canvas.clientWidth, 0, 0, canvas.height / canvas.clientHeight, 0, 0)
        paint(ctx, camera.bounds(), images)
      })
    }
    const camera = comparison_gestures({ canvas, capture, invalidate, can_wipe, change_split })
    for (const path of [capture.reference?.path, capture.current?.path, capture.diff]) {
      if (!path) continue
      const img = new Image()
      img.onload = invalidate
      images.set(path, img)
      img.src = path
    }
    redraw.current = invalidate
    return () => {
      camera.dispose()
      for (const img of images.values()) img.onload = null
      cancelAnimationFrame(frame)
    }
  }, [capture])
  useLayoutEffect(() => redraw.current(), [props.split, props.show_markers, props.show_diff])

  return (
    <div className={`relative min-h-0 flex-1 ${capture.current && capture.reference ? "mt-10" : ""}`}>
      {comparing && <input type="range" className="peer sr-only" min={0} max={100} step={1}
        aria-label="Before and after divider" value={props.split}
        onChange={(event) => props.on_split(Number(event.target.value))} />}
      <canvas ref={canvas_ref} aria-label="Screenshot comparison"
        className="absolute inset-0 size-full touch-none select-none peer-focus-visible:outline-2 peer-focus-visible:-outline-offset-2" />
      {comparing && <ComparisonLabels row={labels} split={props.split} show_split={props.on_split} />}
    </div>
  )
}
