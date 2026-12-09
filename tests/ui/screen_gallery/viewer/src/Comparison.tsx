import { useLayoutEffect, useRef, useState } from "react"
import { X } from "lucide-react"
import { Button } from "./ui/button"
import { ChangeNavigation } from "./ChangeNavigation"
import { ComparisonLabels } from "./ComparisonLabels"
import { Checkbox } from "./ui/checkbox"
import type { Card } from "./board_layout"

type Props = { card: Card; changes: Card[]; visit: (card: Card) => void; close: () => void }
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
    element.focus()
    return () => element.close()
  }, [])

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
      className="fixed inset-0 m-0 h-dvh max-h-none w-screen max-w-none overflow-hidden bg-background text-foreground open:flex open:flex-col"
    >
      <header className="grid shrink-0 grid-cols-[1fr_auto_auto] items-center gap-x-2 gap-y-2 border-b border-border bg-popover px-3 py-2 sm:grid-cols-[1fr_auto_auto_auto] sm:px-5">
        <div>
          <p className="text-xs text-muted-foreground">
            {props.card.group} · {props.card.platform}
          </p>
          <h2 id="comparison-title" className="text-base leading-tight font-semibold">
            {props.card.label}
          </h2>
        </div>
        <div className="col-span-full row-start-2 flex items-center gap-3 text-sm sm:col-span-1 sm:col-start-2 sm:row-start-1 sm:border-r sm:pr-4">
          {capture.diff && (
            <label className="flex items-center gap-2">
              <Checkbox checked={diff} onCheckedChange={(value) => set_diff(value === true)} />
              Diff
            </label>
          )}
          {summary && (
            <span className="text-muted-foreground">
              {percent < 0.01 ? "<0.01" : percent.toFixed(2)}% changed
            </span>
          )}
          {!!summary?.regions?.length && (
            <label className="flex items-center gap-2">
              <Checkbox checked={markers} onCheckedChange={(value) => set_markers(value === true)} />
              Markers
            </label>
          )}
          {!can_compare && (capture.current
            ? <span className="text-new">New</span>
            : <span className="text-error">Error</span>)}
        </div>
        {props.changes.length > 1 && (
          <div className="col-start-2 row-start-1 sm:col-start-3">
            <ChangeNavigation
              in_comparison
              changes={props.changes}
              selected={props.card}
              visit={props.visit}
            />
          </div>
        )}
        <Button
          className="col-start-3 row-start-1 sm:col-start-4"
          variant="ghost"
          size="icon"
          onClick={props.close}
          aria-label="Close"
        >
          <X />
        </Button>
      </header>
      <div ref={viewport} className="mx-4 mt-12 mb-4 grid min-h-0 flex-1 place-items-center">
        <div className="relative" style={{ width: width * scale, height: height * scale }}>
          {can_compare && <ComparisonLabels split={split} diff={show_diff} show_split={show_split} />}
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
