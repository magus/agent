import { type RefObject, useLayoutEffect, useRef, useState } from "react"
import { Eye, EyeOff, X } from "lucide-react"
import { Button } from "./ui/button"
import { ChangeNavigation } from "./ChangeNavigation"
import { ComparisonCanvas } from "./ComparisonCanvas"
import { review_style, type Card } from "./board_layout"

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

  const status = capture.status === "matched" ? null : review_style(capture)
  const show_diff = diff && Boolean(capture.diff)
  const summary = capture.summary
  const percent = summary ? (100 * summary.count) / (summary.total || width * height) : 0
  const has_markers = Boolean(summary?.regions?.length)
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
            {status && <span className={`ml-2 text-sm ${status.text}`}>{status.label}</span>}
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
      {(capture.diff || summary) && (
        <div className="shrink-0 space-y-1 px-3 pt-2 sm:px-5">
          <div className="flex items-center gap-2">
            {capture.diff && <ComparisonToggle label="Diff" pressed={show_diff} on_change={set_diff} />}
            {has_markers && <ComparisonToggle label="Markers" pressed={markers} on_change={set_markers} />}
          </div>
          {summary && (
            <p className="text-xs text-muted-foreground">
              {percent < 0.01 ? "<0.01" : percent.toFixed(2)}% changed
            </p>
          )}
        </div>
      )}
      <ComparisonCanvas
        key={props.card.id}
        capture={capture}
        split={split}
        on_split={set_split}
        show_diff={show_diff}
        show_markers={markers}
      />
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
