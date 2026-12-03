import { useLayoutEffect, useRef } from "react"
import { Button } from "./ui/button"

type Props = {
  split: number
  diff: boolean
  show_split: (value: number) => void
}

export function ComparisonLabels(props: Props) {
  const labels = useRef<HTMLDivElement>(null)

  useLayoutEffect(() => {
    const viewport = window.visualViewport
    if (!viewport) return

    const row = labels.current!
    const image = row.parentElement!
    function position() {
      const { scale, offsetLeft, offsetTop, width, height } = viewport!
      if (scale <= 1.01) {
        row.removeAttribute("style")
        row.removeAttribute("data-visible-side")
        return
      }

      // Pin the labels to the part of the image a phone reviewer can see while pinching.
      const bounds = image.getBoundingClientRect()
      const left = Math.max(offsetLeft, bounds.left)
      const right = Math.min(offsetLeft + width, bounds.right)
      const top = Math.max(offsetTop, bounds.top - 38 / scale)
      const bottom = Math.min(offsetTop + height, bounds.bottom)
      row.style.visibility = right <= left || bottom <= top ? "hidden" : "visible"
      row.style.left = `${left - bounds.left}px`
      row.style.top = `${top - bounds.top}px`
      row.style.bottom = "auto"
      row.style.width = `${Math.max(0, right - left) * scale}px`
      row.style.padding = "4px"
      row.style.transform = `scale(${1 / scale})`

      const divider = bounds.left - 8 + ((bounds.width + 16) * props.split) / 100
      let side = "both"
      if (props.diff) side = "diff"
      else if (divider >= right) side = "before"
      else if (divider <= left) side = "after"
      row.setAttribute("data-visible-side", side)
    }

    position()
    const observer = new ResizeObserver(position)
    observer.observe(image)
    viewport.addEventListener("resize", position)
    viewport.addEventListener("scroll", position)
    return () => {
      observer.disconnect()
      viewport.removeEventListener("resize", position)
      viewport.removeEventListener("scroll", position)
    }
  }, [props.diff, props.split])

  return (
    <div
      ref={labels}
      className="comparison-labels absolute inset-x-0 bottom-full z-2 mb-1 flex origin-top-left items-center justify-between"
    >
      <Button
        variant="secondary"
        size="sm"
        data-side="before"
        aria-pressed={!props.diff && props.split === 100}
        onClick={() => props.show_split(100)}
      >
        Before
      </Button>
      {props.diff && <span className="zoomed-diff rounded bg-popover px-2 py-1 text-xs">Diff</span>}
      <Button
        variant="secondary"
        size="sm"
        data-side="after"
        aria-pressed={!props.diff && props.split === 0}
        onClick={() => props.show_split(0)}
      >
        After
      </Button>
    </div>
  )
}
