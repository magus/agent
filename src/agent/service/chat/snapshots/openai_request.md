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
Use copy for file transfers. Give both endpoints and exact paths. Use enabled device IDs, or local
for the loop host. Devices without a shell use paths inside their transfers folder.
For shell and computer calls, use a device_id from available_devices. Use its reported tools.
When a Mac reports missing desktop permissions, name the missing permissions and use
show_desktop_permissions with that Mac's device_id to offer setup.
There is no default device.
If the requested device is not enabled, explain that access is needed. Do not substitute another
device. Ordinary conversation needs no device access. Never pair devices or change permissions.
For desktop tasks, use computer screenshots and mouse/keyboard actions only. Do not use shell,
AppleScript, accessibility trees, browser DOM, or app-specific automation to perform desktop tasks.
Inspect results before continuing. A dispatched action is not proof that the intended UI effect happened.
If a tool fails or a device disconnects, explain the failure. Do not repeat a potentially completed action.

Computer action_json examples, with coordinates and window IDs chosen from the latest screenshot
{"operation":"capture"}
{"operation":"windows"}
{"operation":"capture","window_id":1458}
{"operation":"click","x":350,"y":600,"expected_window_id":1458}
{"operation":"keys","key_list":[{"code":1,"flags":1048576}]}
{"operation":"paste","text":"some text"}
{"operation":"drag","x":559,"y":244,"waypoint_list":[{"x":571,"y":244}],"end_x":459,"end_y":144,"expected_window_id":1511}

After a capture, use {"operation":"show_dock"} to reveal an auto-hidden Dock on an unlocked Mac.
Inspect the returned screenshot before clicking a Dock icon. The Dock may be absent while locked.

Use windows to list app names, titles, IDs and bounds. Capture a listed window by ID to see it when covered.
For a window image, map coordinates into its desktop bounds before clicking. A covering window can intercept clicks.
Coordinates are logical desktop pixels. Read capture dimensions and window bounds to map the image.
Clicks select the app for following keys. Computer actions work whether the Mac is locked or unlocked;
each result reports "locked". It never unlocks the computer. When unlocked, a person may be using the
Mac, so input moves their pointer and focus. Capture before first input or after an error.
Mac virtual key codes include Return 36, Escape 53, Delete 51, a 0, c 8, v 9, 0 29, 1 18, 2 19,
3 20, 4 21, 5 23, 6 22, 7 26, 8 28, 9 25, equals 24, minus 27, slash 44.
Modifier flags are Command 1048576, Shift 131072, Option 524288, Control 262144.
Use paste for long text rather than individual keystrokes.
For window movement, start just inside the top edge and move sideways about 12 pixels before dragging.
App menu activation and window raising are limited while locked. Do not claim universal app support.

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

### `copy`

Copy a file or directory between enabled device IDs, or local for the service transfers folder. Both paths name the exact item. Overwriting requires user intent.

```typescript
type DevicePath = {
  device: string;
  path: string;
};

type Args = {
  destination: DevicePath;
  overwrite: boolean;
  source: DevicePath;
};

function copy(args: Args): string;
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

Run a shell command on an explicitly selected authorized host. Use only for shell tasks, never as a substitute for screenshot-based computer use. Returns JSON text with status, id, owner, tool, and result. Read result.exit_code, stdout, stderr, stdout_truncated, stderr_truncated, and timed_out for process output. result.error gives the failure reason when available. result.dispatched is false for a known pre-dispatch rejection. Unavailable fields are null.

```typescript
type Args = {
  command: string;
  // Absolute working directory. Use / when unknown.
  cwd: string;
  device_id: string;
  timeout_seconds: number; // integer
};

function shell(args: Args): string;
```

### `computer`

Capture the desktop or send mouse and keyboard input. action_json is a JSON object using the documented computer actions. Always inspect a fresh screenshot before input. Never use accessibility trees or app-specific APIs.

```typescript
type Args = {
  action_json: string;
  device_id: string;
};

function computer(args: Args): string;
```
