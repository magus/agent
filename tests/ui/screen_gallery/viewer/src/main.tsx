import { useEffect, useEffectEvent, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react"
import { createRoot } from "react-dom/client"
import { boardLayout, type Card, type Report } from "./boardLayout"
import { CaptureImages } from "./CaptureImages"
import { boardCamera } from "./boardCamera"
import { CaptureToolbar, pickerScreen } from "./CaptureToolbar"
import { changePosition } from "./ChangeNavigation"
import { Comparison } from "./Comparison"
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from "./ui/context-menu"
declare global {
  interface Window {
    galleryReport: Report
  }
}

const portraitQuery = window.matchMedia("(orientation: portrait)")
function subscribeToOrientation(listener: () => void) {
  portraitQuery.addEventListener("change", listener)
  return () => portraitQuery.removeEventListener("change", listener)
}

const images = new CaptureImages(window.galleryReport)

function Gallery() {
  const portrait = useSyncExternalStore(subscribeToOrientation, () => portraitQuery.matches)
  const board = useMemo(() => boardLayout(window.galleryReport, portrait ? 0.5 : 1.65), [portrait])
  const screen_list = useMemo(() => board.state_list.map(pickerScreen), [board])
  const changes = board.cards.filter((card) => card.capture.status !== "matched")
  const canvas = useRef<HTMLCanvasElement>(null)
  const toolbar = useRef<HTMLElement>(null)
  const fit_button = useRef<HTMLButtonElement>(null)
  const camera = useRef<ReturnType<typeof boardCamera> | null>(null)

  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [comparisonId, setComparisonId] = useState<string | null>(null)
  const [original, setOriginal] = useState<string | null>(null)
  const selected = board.cards.find((card) => card.id === selectedId) ?? null
  const comparison = changes.find((card) => card.id === comparisonId)

  useLayoutEffect(() => {
    camera.current = boardCamera({
      canvas: canvas.current!,
      toolbar: toolbar.current!,
      board,
      images,
      selected,
      open: inspect,
    })
    return () => camera.current?.dispose()
  }, [board])

  const navigate = useEffectEvent((event: KeyboardEvent) => {
    if (!event.key.startsWith("Arrow") || event.defaultPrevented || event.isComposing) return
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return

    const target = event.target
    if (target instanceof HTMLElement) {
      const control = target.closest('input, textarea, select, [role="menu"], [role="dialog"]')
      if (target.isContentEditable || control) return
    }

    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      if (comparison || !screen_list.length) return
      const index = screen_list.findIndex((screen) => screen.focus_card.capture.key === selected?.capture.key)
      const step = event.key === "ArrowDown" ? 1 : -1
      const next_index = Math.max(0, Math.min(index + step, screen_list.length - 1))
      event.preventDefault()
      focus(screen_list[next_index].focus_card)
      return
    }

    const { previous, next } = changePosition(changes, comparison ?? selected)
    const change = event.key === "ArrowRight" ? next : previous
    if (!change) return
    event.preventDefault()
    if (comparison) compare(change)
    else focus(change)
  })

  useEffect(() => {
    // Let menus and dialogs handle Escape before moving focus to the toolbar.
    function fitOnEscape(event: KeyboardEvent) {
      if (event.key !== "Escape" || event.isComposing) return
      focus(null)
      fit_button.current?.focus({ preventScroll: true })
    }
    window.addEventListener("keydown", navigate)
    window.addEventListener("keyup", fitOnEscape)
    return () => {
      window.removeEventListener("keydown", navigate)
      window.removeEventListener("keyup", fitOnEscape)
    }
  }, [])

  function keepFitButtonFocus(event: Event) {
    if (document.activeElement === fit_button.current) event.preventDefault()
  }

  function compare(card: Card) {
    setComparisonId(card.id)
  }

  function inspect(card: Card) {
    if (card.capture.status !== "matched") compare(card)
    else focus(card, "capture")
  }

  function focus(card: Card | null, framing: "pair" | "capture" = "pair") {
    setSelectedId(card?.id ?? null)
    camera.current?.fit(card, framing)
    document.title = card ? card.label + " · Screen gallery" : "Agent · Screen gallery"
  }
  return (
    <main className="relative h-dvh overflow-hidden">
      <CaptureToolbar
        screen_list={screen_list}
        capture_count={board.cards.length}
        changes={changes}
        selected={selected}
        focus={focus}
        fit_button={fit_button}
        toolbar={toolbar}
        onCloseAutoFocus={keepFitButtonFocus}
      />
      <ContextMenu>
        <ContextMenuTrigger asChild>
          <canvas
            onContextMenu={(event) => {
              const card = camera.current?.hit(event.nativeEvent)
              const image = card?.capture.current ?? card?.capture.reference
              setOriginal(image?.path ?? null)
              if (!image) event.preventDefault()
            }}
            ref={canvas}
            tabIndex={0}
            aria-label="Capture board"
            className="block size-full cursor-grab touch-none active:cursor-grabbing"
            onKeyDown={(e) => {
              if (e.key === "Enter" && selected) {
                e.preventDefault()
                inspect(selected)
              }
            }}
          />
        </ContextMenuTrigger>
        {original && (
          <ContextMenuContent onCloseAutoFocus={keepFitButtonFocus}>
            <ContextMenuItem asChild>
              <a href={original} target="_blank" rel="noreferrer">
                Open original image
              </a>
            </ContextMenuItem>
          </ContextMenuContent>
        )}
      </ContextMenu>
      {comparison && (
        <Comparison
          card={comparison}
          changes={changes}
          visit={compare}
          close={() => setComparisonId(null)}
        />
      )}
    </main>
  )
}
createRoot(document.getElementById("root")!).render(<Gallery />)
