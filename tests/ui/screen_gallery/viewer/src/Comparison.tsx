import { type RefObject, useLayoutEffect, useRef, useState } from "react"
import { Eye, EyeOff, X } from "lucide-react"
import { Button } from "./ui/button"
import { ChangeNavigation } from "./ChangeNavigation"
import { ComparisonLabels } from "./ComparisonLabels"
import type { Card } from "./board_layout"

type Props = {
  card: Card
  changes: Card[]
  visit: (card: Card) => void
  close: () => void
  return_focus: RefObject<HTMLButtonElement | null>
}
export function Comparison(props: Props) {
  const capture = props.card.capture
  const dialog = useRef<HTMLDialogElement>(null)
  const viewport = useRef<HTMLDivElement>(null)
  const [scale, set_scale] = useState(0)
  const [split, set_split] = useState(50)
  const [diff, set_diff] = useState(false)
  const [markers, set_markers] = useState(true)
  const width = Math.max(capture.current?.width ?? 0, capture.reference?.width ?? 0, 1)
  const height = Math.max(capture.current?.height ?? 0, capture.reference?.height ?? 0, 1)
  useLayoutEffect(() => {
    const element = dialog.current!
    element.showModal()
    return () => {
      element.close()
      // Closing restores focus to the full-screen canvas. Move it before the next paint.
      if (document.activeElement instanceof HTMLCanvasElement) {
        props.return_focus.current?.focus({ preventScroll: true })
      }
    }
  }, [props.return_focus])

  useLayoutEffect(() => {
    const box = viewport.current!
    const resize = () => set_scale(Math.min(box.clientWidth / width, box.clientHeight / height))
    resize()
    const observer = new ResizeObserver(resize)
    observer.observe(box)
    return () => observer.disconnect()
  }, [width, height])
  const can_compare = !!capture.current && !!capture.reference
  const show_diff = diff && Boolean(capture.diff)
  const summary = capture.summary
  const percent = summary ? (100 * summary.count) / (summary.total || width * height) : 0
  const has_markers = Boolean(summary?.regions?.length)
  const has_controls = Boolean(capture.diff || summary)
  const top_space = has_controls ? "mt-30" : "mt-12"
  const position = `calc(${split}% + ${(16 * split) / 100 - 8}px)`
  function show_split(value: number) {
    set_diff(false)
    set_split(value)
  }
  return (
    <dialog
      ref={dialog}
      aria-labelledby="comparison-title"
      onCancel={props.close}
      className="fixed inset-0 m-0 h-dvh max-h-none w-screen max-w-none overflow-hidden bg-background text-foreground outline-none open:flex open:flex-col"
    >
      <header className="grid shrink-0 grid-cols-[1fr_auto_auto] items-center gap-x-2 gap-y-2 border-b border-border bg-popover px-3 py-2 sm:px-5">
        <div>
          <p className="text-xs text-muted-foreground">
            {props.card.group} · {props.card.platform}
          </p>
          <h2 id="comparison-title" className="text-base leading-tight font-semibold">
            {props.card.label}
            {!can_compare && (capture.current
              ? <span className="ml-2 text-sm text-new">New</span>
              : <span className="ml-2 text-sm text-error">Error</span>)}
          </h2>
        </div>
        {props.changes.length > 1 && (
          <div className="col-start-2 row-start-1">
            <ChangeNavigation
              in_comparison
              changes={props.changes}
              selected={props.card}
              visit={props.visit}
            />
          </div>
        )}
        <Button
          className="col-start-3 row-start-1"
          variant="ghost"
          size="icon"
          onClick={props.close}
          aria-label="Close"
        >
          <X />
        </Button>
      </header>
      <div ref={viewport} className={`mx-4 mb-4 grid min-h-0 flex-1 place-items-center ${top_space}`}>
        <div className="relative" style={{ width: width * scale, height: height * scale }}>
          {has_controls && (
            <div className="absolute bottom-full left-0 mb-13 w-max space-y-1">
              <div className="flex items-center gap-2">
                {capture.diff && (
                  <ComparisonToggle label="Diff" pressed={show_diff} on_change={set_diff} />
                )}
                {has_markers && (
                  <ComparisonToggle label="Markers" pressed={markers} on_change={set_markers} />
                )}
              </div>
              {summary && (
                <p className="text-xs text-muted-foreground">
                  {percent < 0.01 ? "<0.01" : percent.toFixed(2)}% changed
                </p>
              )}
            </div>
          )}
          {can_compare && !show_diff && <ComparisonLabels split={split} show_split={show_split} />}
          {[capture.reference, capture.current].map(
            (img, i) =>
              img && (
                <div
                  key={i}
                  className="absolute inset-0"
                  style={{
                    clipPath:
                      can_compare && i === 1
                        ? `inset(0 0 0 clamp(0%, ${position}, 100%))`
                        : can_compare
                          ? `inset(0 calc(100% - clamp(0%, ${position}, 100%)) 0 0)`
                          : undefined,
                  }}
                >
                  <img
                    src={img.path}
                    alt={i ? "After" : "Before"}
                    style={{ width: img.width * scale }}
                  />
                </div>
              ),
          )}
          {diff && capture.diff && (
            <img className="absolute inset-0 size-full" src={capture.diff} alt="Pixel difference" />
          )}
          {markers &&
            summary?.regions?.map(([x, y, w, h]) => (
              <i
                key={x + "/" + y}
                aria-hidden="true"
                className="pointer-events-none absolute -translate-1/2 outline-2 outline-pink-500"
                style={{
                  left: (x + w / 2) * scale,
                  top: (y + h / 2) * scale,
                  width: Math.max(12, w * scale),
                  height: Math.max(12, h * scale),
                }}
              />
            ))}
          {can_compare && !show_diff && (
            <>
              <input
                className="wipe peer"
                type="range"
                step=".1"
                min="0"
                max="100"
                value={split}
                onChange={(e) => show_split(Number(e.target.value))}
                aria-label="Before and after divider"
              />
              <div
                className="pointer-events-none absolute inset-y-0 w-px bg-white shadow peer-focus-visible:ring-2"
                style={{ left: position }}
              >
                <span className="absolute top-1/2 -translate-1/2 rounded-full border bg-background px-1 text-sm">
                  ↔
                </span>
              </div>
            </>
          )}
        </div>
      </div>
    </dialog>
  )
}

type ToggleProps = {
  label: string
  pressed: boolean
  on_change: (pressed: boolean) => void
}

function ComparisonToggle(props: ToggleProps) {
  const VisibilityIcon = props.pressed ? Eye : EyeOff
  return (
    <Button
      size="sm"
      variant={props.pressed ? "default" : "outline"}
      className="aria-[pressed=false]:text-muted-foreground"
      aria-pressed={props.pressed}
      onClick={() => props.on_change(!props.pressed)}
    >
      <VisibilityIcon aria-hidden="true" />
      {props.label}
    </Button>
  )
}
