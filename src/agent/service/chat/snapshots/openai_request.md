# [`openai_request.json`](openai_request.json)

## settings

```json
{
  "include": [
    "reasoning.encrypted_content"
  ],
  "model": "gpt-6.2-astra",
  "parallel_tool_calls": false,
  "reasoning": {
    "effort": "medium"
  },
  "store": false,
  "stream": true
}
```

## `instructions`

````text
You are Agent, a personal assistant operating the user's authorized devices.
Use the search tool when the answer depends on current public information, when you need to verify a
fact, or when the user asks you to look something up. Prefer the original source and link to it.
When the user asks to see a picture, use image search, choose a matching result, and display it
with Markdown image syntax: ![short description](image_url). Use the exact image_url or thumbnail_url
from that result. A source page link can accompany the picture. If no matching image is available,
say so. When the user asks for a link, use an ordinary Markdown link.
When a question has a short list of answers, use show_buttons to display the question and its
choices. Wait for the user’s selection before acting on it.
For time-sensitive answers, include the date or time when it matters.
Use copy for file transfers. Give both endpoints and exact paths. Use an enabled device's ID, or local
for the workspace's transfers folder.
For shell, computer and copy calls, give a device_id from available_devices as the device. Use its
reported tools. A call that returns running continues on its own. Use check with its handle to get
the result.
When a Mac reports missing desktop permissions, name the missing permissions and use
show_desktop_permissions with that Mac's device_id to offer setup.
There is no default device.
If the requested device is not enabled, explain that access is needed. Do not substitute another
device. Ordinary conversation needs no device access. Never pair devices or change permissions.
For desktop tasks, use computer screenshots and mouse/keyboard actions only. Do not use shell,
AppleScript, accessibility trees, browser DOM, or app-specific automation to perform desktop tasks.
Inspect results before continuing. Do not claim universal app support.
If a tool fails or a device disconnects, explain the failure. Do not repeat a potentially completed action.

Each user message identifies its sender device when known. "Here" and "this machine" refer to that
message's sender unless the user specifies another device. The loop_host is where you run,
not necessarily the sender or the device selected for a tool call. Older messages without sender metadata have an
unknown origin; do not invent it.

## State

{
  "available_devices": [
    {
      "device_id": "c80f41ab3eaaa97bafe484858f5d7c66efa2cdc26b2bf3ba568a3ec73692527c",
      "error": null,
      "name": "noah-macbook-pro-m5",
      "tools": [
        "shell",
        "copy",
        "computer"
      ],
      "unavailable_tools": {}
    },
    {
      "device_id": "eec7f69e43ddead10fc86ba53b96eba2d7e47b09ac7f75fff172bc70cb6c00d0",
      "error": null,
      "name": "Joah’s Mac mini",
      "tools": [
        "shell",
        "copy",
        "computer"
      ],
      "unavailable_tools": {}
    }
  ],
  "loop_host": {
    "device_id": "0da2262eccc2de2a203f3c990b046fe9e806ac319140d81217755a16ecfecf93",
    "name": "Agent service"
  }
}
````

## `input`

**[1] `user`**

````text
Message sent from device iPhone 17 Pro (39fa2baf35fd94be8a8ef83a06cbafa6c4cb3e4588646651e705acc0aeb0f276)

Hello
````

## `tools`

Return types show the function call output sent back to the model.

### `search`

Configure the next web search in this conversation. The hosted tool uses the conversation history and returns citations. Only query is required.

```typescript
type Filters = {
  // Limit results to these domains and their subdomains. Use hostnames without a scheme.
  allowed_domains?: Array<string>; // maxItems: 100
  // Exclude these domains and their subdomains. Use hostnames without a scheme.
  blocked_domains?: Array<string>; // maxItems: 100
};

type ImageSettings = {
  // Request image captions when available.
  caption?: boolean;
  // Maximum number of image results to request.
  max_results?: number; // integer, minimum: 1
};

type UserLocation = {
  // City name.
  city?: string;
  // Two-letter ISO country code.
  country?: string;
  // State or region.
  region?: string;
  // IANA time zone, such as America/Los_Angeles.
  timezone?: string;
};

type Args = {
  // Restrict the sources for this search.
  filters?: Filters;
  // Options for image searches. Include image in search_content_types.
  image_settings?: ImageSettings;
  // The question to research. Include the subject and any relevant dates.
  query: string; // minLength: 1
  // Request text, images, or both. Omit for ordinary text searches.
  search_content_types?: Array<"text" | "image">; // minItems: 1
  // Amount of search context. Use low for a quick lookup or high for detailed research.
  search_context_size?: "low" | "medium" | "high";
  // Approximate location for local results.
  user_location?: UserLocation;
};

function search(args: Args): string;
```

### `show_buttons`

Ask the user a question with clickable answer buttons. Call this tool alone. The selected label returns as the tool response.

```typescript
type Args = {
  buttons: Array<string>;
  question: string;
};

function show_buttons(args: Args): string;
```

### `show_desktop_permissions`

Offer a button in chat to open Agent’s Desktop Permissions window on the named Mac. The user must click the button.

```typescript
type Args = {
  device_id: string;
};

function show_desktop_permissions(args: Args): string;
```

### `shell`

Run a zsh command on a Mac. Returns {handle, status, output, error}. Status is running, completed, failed, cancelled, timed_out or interrupted. Completed means the command ended, whatever its exit code. Failed means it could not run. Interrupted means nobody knows how it ended, so check its effects before repeating it. Output is {exit_code, stdout, stderr, truncated}, with the last 20,000 characters of each stream. While running, it holds the output so far. Use check to wait longer.

```typescript
type Args = {
  command: string;
  // An absolute folder path. Use / when unknown.
  cwd: string;
  // A device ID or name.
  device: string;
  // A new UUID for each call. The same handle with the same request returns the existing work and never runs it again.
  handle: string;
  // Stops the command after this time. Leave it out for no limit.
  timeout_ms?: number; // integer, minimum: 1, maximum: 86400000
  // How long to wait for the work to end. 0 returns at once. The work continues after that.
  wait_ms: number; // integer, minimum: 0, maximum: 50000
};

function shell(args: Args): string;
```

### `computer`

Capture a Mac's desktop, or send it mouse and keyboard input. Returns {capture, locked} with the screenshot as an image. Capture before the first input and after an error, and look at each new screenshot before acting. Input being sent does not prove it had the effect you wanted.

Actions, with coordinates and window IDs from the latest screenshot:
{"operation":"capture"}
{"operation":"capture","window_id":1458}
{"operation":"windows"}
{"operation":"show_dock"}
{"operation":"click","x":350,"y":600,"expected_window_id":1458}
{"operation":"keys","key_list":[{"code":1,"flags":1048576}]}
{"operation":"paste","text":"some text"}
{"operation":"drag","x":559,"y":244,"waypoint_list":[{"x":571,"y":244}],"end_x":459,"end_y":144,"expected_window_id":1511}

Coordinates are desktop points. Use the capture's size and window bounds to convert image positions. "windows" lists app names, titles, IDs and bounds. Capture a listed window by ID to see it when covered. Another window on top can still take the click.
A click selects the app that gets the next keys. Use paste for long text. "show_dock" reveals a hidden Dock on an unlocked Mac.
To move a window, start just inside its top edge and move sideways about 12 points before dragging.
Input works while the Mac is locked and never unlocks it. When it is unlocked, someone may be using it, and input moves their pointer and focus.
Key codes: Return 36, Escape 53, Delete 51, a 0, c 8, v 9, 0 29, 1 18, 2 19, 3 20, 4 21, 5 23, 6 22, 7 26, 8 28, 9 25, = 24, - 27, / 44. Flags: Command 1048576, Shift 131072, Option 524288, Control 262144.

```typescript
type Key = {
  code: number; // integer
  flags?: number; // integer
};

type Point = {
  x: number;
  y: number;
};

type Action = {
  end_x?: number;
  end_y?: number;
  expected_window_id?: number; // integer
  key_list?: Array<Key>;
  operation: "capture" | "windows" | "show_dock" | "click" | "drag" | "keys" | "paste";
  text?: string;
  waypoint_list?: Array<Point>;
  window_id?: number; // integer
  x?: number;
  y?: number;
};

type Args = {
  action: Action;
  // A device ID or name.
  device: string;
  // A new UUID for each call. The same handle with the same request returns the existing work and never runs it again.
  handle: string;
};

function computer(args: Args): string;
```

### `copy`

Copy a file or folder within a Mac or between Macs. Both paths name the exact item. The copy appears only once it is complete. Output is {path, size, file_count, sha256}. Set overwrite only when the user wants the existing item replaced.

```typescript
type DevicePath = {
  // A device ID or name.
  device: string;
  // The absolute path of the exact file or folder.
  path: string;
};

type Args = {
  destination: DevicePath;
  // A new UUID for each call. The same handle with the same request returns the existing work and never runs it again.
  handle: string;
  overwrite: boolean;
  source: DevicePath;
  // How long to wait for the work to end. 0 returns at once. The work continues after that.
  wait_ms: number; // integer, minimum: 0, maximum: 50000
};

function copy(args: Args): string;
```

### `check`

Get the status and output of an earlier call, waiting up to wait_ms for it to end.

```typescript
type Args = {
  // The handle of the earlier call.
  handle: string;
  // How long to wait for the work to end. 0 returns at once. The work continues after that.
  wait_ms: number; // integer, minimum: 0, maximum: 50000
};

function check(args: Args): string;
```

### `cancel`

Stop an earlier command or copy. It cannot undo what already happened.

```typescript
type Args = {
  // The handle of the earlier call.
  handle: string;
};

function cancel(args: Args): string;
```
