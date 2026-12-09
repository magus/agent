import { useLayoutEffect, useRef, useState } from "react"
import { Button } from "./ui/button"

type Props = {
  split: number
  show_split: (value: number) => void
}

export function ComparisonLabels(props: Props) {
  const labels = useRef<HTMLDivElement>(null)

  const [before_share, set_before_share] = useState(props.split / 100)

  useLayoutEffect(() => {
    const viewport = window.visualViewport

    const row = labels.current!
    const image = row.parentElement!
    function position() {
      const bounds = image.getBoundingClientRect()
      const zoomed = viewport && viewport.scale > 1.01
      const left = zoomed ? Math.max(viewport.offsetLeft, bounds.left) : bounds.left
      const right = zoomed ? Math.min(viewport.offsetLeft + viewport.width, bounds.right) : bounds.right
      const divider = bounds.left - 8 + ((bounds.width + 16) * props.split) / 100
      if (right > left) {
        const share = (divider - left) / (right - left)
        set_before_share(Math.max(0, Math.min(1, share)))
      }

      if (!zoomed) {
        row.removeAttribute("style")
        return
      }

      // Pin the labels to the part of the image a phone reviewer can see while pinching.
      const { scale, offsetTop, height } = viewport
      const top = Math.max(offsetTop, bounds.top - 38 / scale)
      const bottom = Math.min(offsetTop + height, bounds.bottom)
      row.style.visibility = right <= left || bottom <= top ? "hidden" : "visible"
      row.style.left = `${left - bounds.left}px`
      row.style.top = `${top - bounds.top}px`
      row.style.bottom = "auto"
      row.style.width = `${Math.max(0, right - left) * scale}px`
      row.style.padding = "4px"
      row.style.transform = `scale(${1 / scale})`
    }

    position()
    const observer = new ResizeObserver(position)
    observer.observe(image)
    viewport?.addEventListener("resize", position)
    viewport?.addEventListener("scroll", position)
    return () => {
      observer.disconnect()
      viewport?.removeEventListener("resize", position)
      viewport?.removeEventListener("scroll", position)
    }
  }, [props.split])

  const minimum_opacity = 0.25
  const opacity_range = 1 - minimum_opacity
  const before_opacity = minimum_opacity + opacity_range * before_share
  const after_opacity = minimum_opacity + opacity_range * (1 - before_share)
  return (
    <div
      ref={labels}
      className="comparison-labels absolute inset-x-0 bottom-full z-2 mb-1 flex origin-top-left items-center justify-between"
    >
      <Button
        variant="secondary"
        size="sm"
        className="gap-1.5 text-before transition-none"
        style={{ opacity: before_opacity }}
        data-side="before"
        aria-pressed={props.split === 100}
        onClick={() => props.show_split(100)}
      >
        <span aria-hidden="true" className="h-3 w-4 rounded-xs border border-current bg-linear-to-r from-current from-50% to-transparent to-50%" />
        Before
      </Button>
      {/* Clip the guides between the buttons. Position the split against the full image width. */}
      <div aria-hidden="true" className="pointer-events-none mx-1.5 h-px flex-1 [clip-path:inset(0)]">
        <span
          className="absolute left-0 h-px bg-before"
          style={{ width: `max(0px, calc(${before_share * 100}% - 3px))`, opacity: before_opacity }}
        />
        <span
          className="absolute right-0 h-px bg-after"
          style={{ width: `max(0px, calc(${(1 - before_share) * 100}% - 3px))`, opacity: after_opacity }}
        />
      </div>
      <Button
        variant="secondary"
        size="sm"
        className="gap-1.5 text-after transition-none"
        style={{ opacity: after_opacity }}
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
