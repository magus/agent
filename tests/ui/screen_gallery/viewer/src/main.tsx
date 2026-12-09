import { useEffect, useEffectEvent, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react"
import { createRoot } from "react-dom/client"
import { board_layout, type Card, type Report } from "./board_layout"
import { CaptureImages } from "./CaptureImages"
import { board_camera } from "./board_camera"
import { CaptureToolbar, picker_screen } from "./CaptureToolbar"
import { change_position } from "./ChangeNavigation"
import { Comparison } from "./Comparison"
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from "./ui/context-menu"
declare global {
  interface Window {
    gallery_report: Report
  }
}

const portrait_query = window.matchMedia("(orientation: portrait)")
function subscribe_to_orientation(listener: () => void) {
  portrait_query.addEventListener("change", listener)
  return () => portrait_query.removeEventListener("change", listener)
}

const images = new CaptureImages(window.gallery_report)

function Gallery() {
  const portrait = useSyncExternalStore(subscribe_to_orientation, () => portrait_query.matches)
  const board = useMemo(() => board_layout(window.gallery_report, portrait ? 0.5 : 1.65), [portrait])
  const screen_list = useMemo(() => board.state_list.map(picker_screen), [board])
  const changes = board.cards.filter((card) => card.capture.status !== "matched")
  const canvas = useRef<HTMLCanvasElement>(null)
  const toolbar = useRef<HTMLElement>(null)
  const fit_button = useRef<HTMLButtonElement>(null)
  const camera = useRef<ReturnType<typeof board_camera> | null>(null)

  const [selected_id, set_selected_id] = useState<string | null>(null)
  const [comparison_id, set_comparison_id] = useState<string | null>(null)
  const [original, set_original] = useState<string | null>(null)
  const selected = board.cards.find((card) => card.id === selected_id) ?? null
  const comparison = changes.find((card) => card.id === comparison_id)

  useLayoutEffect(() => {
    camera.current = board_camera({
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

    const { previous, next } = change_position(changes, comparison ?? selected)
    const change = event.key === "ArrowRight" ? next : previous
    if (!change) return
    event.preventDefault()
    if (comparison) compare(change)
    else focus(change)
  })

  useEffect(() => {
    // Let menus and dialogs handle Escape before moving focus to the toolbar.
    function fit_on_escape(event: KeyboardEvent) {
      if (event.key !== "Escape" || event.isComposing) return
      focus(null)
      fit_button.current?.focus({ preventScroll: true })
    }
    window.addEventListener("keydown", navigate)
    window.addEventListener("keyup", fit_on_escape)
    return () => {
      window.removeEventListener("keydown", navigate)
      window.removeEventListener("keyup", fit_on_escape)
    }
  }, [])

  function keep_fit_button_focus(event: Event) {
    if (document.activeElement === fit_button.current) event.preventDefault()
  }

  function compare(card: Card) {
    set_comparison_id(card.id)
  }

  function inspect(card: Card) {
    if (card.capture.status !== "matched") compare(card)
    else focus(card, "capture")
  }

  function focus(card: Card | null, framing: "pair" | "capture" = "pair") {
    set_selected_id(card?.id ?? null)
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
        on_close_auto_focus={keep_fit_button_focus}
      />
      <ContextMenu>
        <ContextMenuTrigger asChild>
          <canvas
            onContextMenu={(event) => {
              const card = camera.current?.hit(event.nativeEvent)
              const image = card?.capture.current ?? card?.capture.reference
              set_original(image?.path ?? null)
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
          <ContextMenuContent onCloseAutoFocus={keep_fit_button_focus}>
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
          close={() => set_comparison_id(null)}
          return_focus={fit_button}
        />
      )}
    </main>
  )
}
createRoot(document.getElementById("root")!).render(<Gallery />)
