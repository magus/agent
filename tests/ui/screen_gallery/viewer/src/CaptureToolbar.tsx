import { type RefObject, useState } from "react"
import { Popover } from "radix-ui"
import { Command } from "cmdk"
import { Check, ChevronDown, Scan, Search } from "lucide-react"
import { ChangeNavigation } from "./ChangeNavigation"
import { Button } from "./ui/button"
import { is_new_capture, type Card, type ScreenState } from "./board_layout"

type Props = {
  screen_list: PickerScreen[]
  capture_count: number
  changes: Card[]
  selected: Card | null
  focus: (card: Card | null) => void
  fit_button: RefObject<HTMLButtonElement | null>
  toolbar: RefObject<HTMLElement | null>
  on_close_auto_focus: (event: Event) => void
}

export function CaptureToolbar(props: Props) {
  const [open, set_open] = useState(false)
  const [query, set_query] = useState("")
  const { screen_list } = props
  const selected_key = props.selected?.capture.key
  const groups = new Map<string, PickerScreen[]>()
  for (const screen of filter_screens(screen_list, query)) {
    const group = screen.focus_card.group
    if (!groups.has(group)) groups.set(group, [])
    groups.get(group)!.push(screen)
  }

  function change_open(value: boolean) {
    set_open(value)
    if (!value) set_query("")
  }
  return (
    <header
      ref={props.toolbar}
      className="absolute top-2 left-1/2 z-10 flex w-max max-w-[calc(100%_-_1rem)] -translate-x-1/2 items-center gap-1 rounded-xl border border-border bg-popover p-1 shadow-md"
    >
      <Button
        ref={props.fit_button}
        variant="ghost"
        size="icon"
        aria-label="Fit all"
        aria-keyshortcuts="Escape"
        onClick={() => props.focus(null)}
      >
        <Scan />
      </Button>
      <div className="flex h-6 shrink-0 items-center border-x border-border px-1.5">
        <ChangeNavigation
          changes={props.changes}
          max_count={props.capture_count}
          selected={props.selected}
          visit={props.focus}
        />
      </div>
      <Popover.Root open={open} onOpenChange={change_open}>
        <Popover.Trigger asChild>
          <Button
            variant="ghost"
            role="combobox"
            aria-label="Select screen"
            aria-keyshortcuts="ArrowUp ArrowDown"
            aria-expanded={open}
            className="h-11 min-w-0 w-72 shrink justify-between text-left font-normal"
            onKeyDown={(event) => {
              if (
                !open &&
                event.key.length === 1 &&
                event.key.trim() &&
                !event.metaKey &&
                !event.ctrlKey &&
                !event.altKey
              ) {
                event.preventDefault()
                set_query(event.key)
                set_open(true)
              }
            }}
          >
            <span className="min-w-0 flex-1">
              {props.selected ? (
                <>
                  <span className="block truncate text-[11px] leading-tight text-muted-foreground">
                    {props.selected.group}
                  </span>
                  <span className="mt-0.5 block truncate font-medium leading-tight">
                    {props.selected.label}
                  </span>
                </>
              ) : (
                <span>
                  All screens{" "}
                  <span className="ml-1 text-xs text-muted-foreground">
                    ({screen_list.length})
                  </span>
                </span>
              )}
            </span>
            <ChevronDown className="size-3.5 text-muted-foreground" />
          </Button>
        </Popover.Trigger>
        <Popover.Portal>
          <Popover.Content
            onCloseAutoFocus={props.on_close_auto_focus}
            align="end"
            sideOffset={8}
            collisionPadding={8}
            className="z-20 w-[min(25rem,calc(100vw-1rem))] overflow-hidden rounded-xl border border-border bg-popover shadow-2xl"
          >
            <Command
              shouldFilter={false}
              label="Choose screen"
              defaultValue={query ? undefined : selected_key}
            >
              <div className="flex items-center gap-2 border-b px-4">
                <Search size={16} className="text-muted-foreground" />
                <Command.Input
                  autoFocus
                  value={query}
                  onValueChange={set_query}
                  aria-label="Filter screens"
                  placeholder="Filter screens"
                  className="h-11 w-full bg-transparent text-sm outline-none"
                />
              </div>
              <Command.List className="max-h-[min(60dvh,29rem)] overflow-y-auto p-1.5">
                <Command.Empty className="p-4 text-sm text-muted-foreground">
                  No matching screens
                </Command.Empty>
                {Array.from(groups, ([group, screens]) => (
                  <Command.Group
                    key={group}
                    heading={group}
                    className="[&+[cmdk-group]]:mt-2 [&_[cmdk-group-heading]]:px-2.5 [&_[cmdk-group-heading]]:py-2 [&_[cmdk-group-heading]]:text-xs [&_[cmdk-group-heading]]:font-semibold [&_[cmdk-group-heading]]:text-muted-foreground"
                  >
                    {screens.map((screen) => (
                      <Command.Item
                        key={screen.focus_card.capture.key}
                        value={screen.focus_card.capture.key}
                        onSelect={() => {
                          props.focus(screen.focus_card)
                          change_open(false)
                        }}
                        className="flex cursor-pointer items-center gap-2 rounded-md px-2.5 py-1.5 text-sm data-[selected=true]:bg-accent"
                      >
                        <span>{screen.focus_card.label}</span>
                        {selected_key === screen.focus_card.capture.key && <Check size={14} />}
                        <span className="ml-auto flex items-center gap-2">
                          {screen.change_list.map((card) => {
                            const position = props.changes.indexOf(card) + 1
                            const is_new = is_new_capture(card.capture)
                            const label = is_new ? `New ${position}` : `Change ${position}`
                            const color = is_new ? "bg-new" : "bg-change"
                            return (
                              <span
                                key={card.id}
                                aria-label={`${label} on ${card.platform}`}
                                className={`rounded px-1.5 text-[11px] font-semibold text-neutral-900 ${color}`}
                              >
                                {is_new ? label : position}
                              </span>
                            )
                          })}
                          {screen.platform_list.length === 1 && (
                            <span className="text-xs text-muted-foreground">
                              {screen.platform_list[0]}
                            </span>
                          )}
                        </span>
                      </Command.Item>
                    ))}
                  </Command.Group>
                ))}
              </Command.List>
            </Command>
          </Popover.Content>
        </Popover.Portal>
      </Popover.Root>
    </header>
  )
}

type PickerScreen = { focus_card: Card; platform_list: string[]; change_list: Card[] }

export function picker_screen(state: ScreenState): PickerScreen {
  const change_list = state.card_list.filter((card) => card.capture.status !== "matched")
  const platform_list = state.card_list.map((card) => card.platform)
  return { focus_card: change_list[0] ?? state.card_list[0], platform_list, change_list }
}

function filter_screens(screen_list: PickerScreen[], query: string) {
  if (!query.trim()) return screen_list
  const words = query.trim().toLowerCase().split(/\s+/)
  const results = screen_list.filter((screen) => {
    const card = screen.focus_card
    const text = [card.group, card.label, ...screen.platform_list, card.note]
      .join(" ")
      .toLowerCase()
    return words.every((word) => text.includes(word))
  })
  return results.sort((a, b) => Number(!a.change_list.length) - Number(!b.change_list.length))
}
