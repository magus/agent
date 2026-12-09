import { ChevronLeft, ChevronRight } from "lucide-react"
import { Button } from "./ui/button"
import { review_style, type Card } from "./board_layout"

type Props = {
  changes: Card[]
  max_count?: number
  selected: Card | null
  visit: (card: Card) => void
  in_comparison?: boolean
}
export function ChangeNavigation(props: Props) {
  const count = props.changes.length
  const max_count = props.max_count ?? count
  const arrow_visibility = count ? undefined : "invisible"
  const { previous, current, next, position } = change_position(props.changes, props.selected)
  const counter = `${position} / ${count}`
  const inspecting_match = props.selected?.capture.status === "matched"
  const style = current && review_style(current.capture)
  const review_color = style?.text
  const focus_label = style?.label === "New" ? "new capture" : style?.label.toLowerCase()
  const counter_color = inspecting_match ? "text-muted-foreground" : review_color
  return (
    <nav
      aria-label="Changes"
      className="relative flex shrink-0 items-center text-xs whitespace-nowrap tabular-nums"
    >
      <Button
        className={arrow_visibility}
        variant="ghost"
        size="icon"
        aria-label="Previous change"
        aria-keyshortcuts="ArrowLeft"
        disabled={!previous}
        onClick={() => props.visit(previous)}
      >
        <ChevronLeft />
      </Button>
      <div className="grid text-center font-semibold [&>*]:col-start-1 [&>*]:row-start-1">
        <span aria-hidden="true" className="invisible px-1.5">
          {max_count} / {max_count}
        </span>
        {count > 0 && props.in_comparison && (
          <span className={`px-1.5 ${review_color}`}>{counter}</span>
        )}
        {count > 0 && !props.in_comparison && (
          <button
            type="button"
            onClick={() => props.visit(current)}
            aria-label={`Focus ${focus_label} ${position} of ${count}`}
            className={`cursor-pointer rounded px-1.5 py-1 focus-visible:outline-2 ${counter_color}`}
          >
            {counter}
          </button>
        )}
      </div>
      <Button
        className={arrow_visibility}
        variant="ghost"
        size="icon"
        aria-label="Next change"
        aria-keyshortcuts="ArrowRight"
        disabled={!next}
        onClick={() => props.visit(next)}
      >
        <ChevronRight />
      </Button>
      {!count && (
        <span className="absolute inset-0 grid place-items-center text-muted-foreground">
          No changes
        </span>
      )}
    </nav>
  )
}

export function change_position(change_list: Card[], selected: Card | null) {
  const index = change_list.findIndex((card) => card.id === selected?.id)
  const position = Math.max(0, index) + 1
  return {
    position,
    previous: change_list[index - 1],
    current: change_list[position - 1],
    next: change_list[index + 1],
  }
}
