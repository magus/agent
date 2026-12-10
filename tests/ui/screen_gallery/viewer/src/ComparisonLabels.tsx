import type { RefObject } from "react"
import { Button } from "./ui/button"

type Props = {
  row: RefObject<HTMLDivElement | null>
  split: number
  show_split: (value: number) => void
}

export function ComparisonLabels(props: Props) {
  return (
    <div ref={props.row} className="pointer-events-none absolute z-1 flex -translate-y-full justify-between [&>button]:pointer-events-auto">
      <Button
        variant="secondary"
        size="sm"
        className="gap-1.5 text-before transition-none"
        style={{ opacity: "calc(0.25 + 0.75 * var(--before-share))" }}
        data-side="before"
        aria-pressed={props.split === 100}
        onClick={() => props.show_split(100)}
      >
        <span aria-hidden="true" className="h-3 w-4 rounded-xs border border-current bg-linear-to-r from-current from-50% to-transparent to-50%" />
        Before
      </Button>
      <Button
        variant="secondary"
        size="sm"
        className="gap-1.5 text-after transition-none"
        style={{ opacity: "calc(1 - 0.75 * var(--before-share))" }}
        data-side="after"
        aria-pressed={props.split === 0}
        onClick={() => props.show_split(0)}
      >
        After
        <span aria-hidden="true" className="h-3 w-4 rounded-xs border border-current bg-linear-to-l from-current from-50% to-transparent to-50%" />
      </Button>
    </div>
  )
}
