const names = ["", "Welcome", "Secret key", "Join workspace", "Workspace", "Workspaces", "Workspace settings", "Devices", "", "Settings", "Clients", "New client", "Client details"];
const sheet = new Set([3, 5, 6, 11, 12]);
const checkmark = '<svg class="checkmark" aria-hidden="true" viewBox="0 0 24 24" width="1em" height="1em"><path d="m4 12 5 5 11-11" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"/></svg>';
const samples = [[], ["Agent", "Create workspace", "Join workspace"], ["Secret key", "I saved my key"], ["Invite link", "Tool", "Request access"], ["Studio ⌄", "Devices", "Clients", "Settings"], ["Workspaces　＋", checkmark + " Studio", "Field notes"], ["Name · Studio", "Replace secret key"], ["‹　 Devices　 ＋", "● iPhone", "● Studio Mac", "○ Test Mac", "○ Mac mini"], ["Studio Mac　✎", "Admin · Tool"], ["Open at login", "Computer Use", "Accessibility", "Screen Recording"], ["‹　 Clients　 ＋", "Build · Last seen 2 minutes ago"], ["Name", "Allowed devices"], ["Build", "Allowed devices", "Pairing command"]];
const exits = ["", "Create → 2 · Join → 3", "Create → 4", "Request → 5", "Switch → 5 · Settings → 6 · Devices → 7 · Clients → 10", "Select → 4 · Add → 5", "Replace key → 4", "Invite → 3 on recipient", "Back → 7", "", "New → 11 · Select → 12", "Create → 12", "Delete → 10"];
const refDir = "../../../../.scratch/2026-12-04-03-27-workspace-client-references/";
const refs = { 1: "linear-iphone-welcome.png", 5: "linear-iphone-workspace-picker.png", 6: "linear-iphone-settings.png", 7: "chatgpt-mac-device-menu.png", 10: "linear-mac-sessions.png", 11: "ScreenRecording_12-04-2026 03-46-00_1.1796384969750.mp4" };
const view = document.querySelector("#view");
let request_countdown_timer;
let state = {
  platform: "Mac",
  id: 0,
  historyList: [],
  dialog: "",
  pairing: "",
  result: "",
  permission: false,
  accessibilityAllowed: false,
  open_at_login: false,
  blockedDesktop: "",
  offered_admin: false,
  offered_tool: true,
  offered_link: "",
  draft: "",
  selected_device_ids: [],
  workspace: "Studio",
  workspaceNames: {},
  nameDraft: null,
  device_edit: null,
  membership: {},
  application: null,
  sample_request: null,
  other_device_list: [],
  device_platform: "",
  device: "Studio Mac",
  client: "",
  hasDevice: true,
  adding: false,
  lastAdmin: false,
  keyVersionByWorkspace: {},
  deviceAdmin: true,
  deviceTool: true,
  idleError: false,
  invite: "",
  keyMode: false,
  save_key_state: "initial",
  acknowledge_at: 0,
  offline: false,
  used: false,
  entries: Object.create(null),
  spaces: {},
};

let actions = [];

function saveEntry() {
  if (!state.client) return;
  const entry = state.entries[state.client] ??= {};
  entry.id ??= "2b925c4c-0637-4778-adb1-271fbac77123";
  entry.device_ids ??= ["primary"];
  entry.code ??= "0347";
  entry.app ??= "Codex";
  entry.pairing = state.pairing;
  entry.result = state.result;
  entry.used = state.used;
}
function selectEntry(name) {
  saveEntry();
  state.client = name;
  state.pairing = state.entries[name].pairing;
  state.result = state.entries[name].result;
  state.used = state.entries[name].used;
  state.blockedDesktop = "";
  go(12);
}
// The fixture key stays stable when the display name changes.
function workspaceName(key = state.workspace) {
  return state.workspaceNames?.[key] ?? key;
}

function iconButton(label, symbol, fn, disabled = false) {
  const action = actions.push(fn) - 1;
  return '<button type="button" class="icon-button" data-action="' + action + '" aria-label="' +
    label + '" title="' + label + '"' + (disabled ? " disabled" : "") + '><span aria-hidden="true">' +
    symbol + '</span></button>';
}

function finishNameEdit(save) {
  if (save) {
    const name = state.nameDraft.trim();
    if (!name) return;
    state.workspaceNames[state.workspace] = name;
  }
  state.nameDraft = null;
  render();
  view.querySelector(".workspace-name button")?.focus();
}

function nameEditor() {
  const editing = state.nameDraft != null;
  const editor = editing ? '<input data-field="name" aria-label="Workspace name" enterkeyhint="done" value="' +
    esc(state.nameDraft) + '">' : '<span class="name-value">' + esc(workspaceName()) + '</span>';
  const edit = () => {
    state.nameDraft = workspaceName();
    render();
    view.querySelector('[data-field="name"]').select();
  };
  const controls = editing ? iconButton("Save name", checkmark, () => finishNameEdit(true), !state.nameDraft.trim()) :
    iconButton("Edit workspace name", "✎", edit);
  return '<div class="name-editor workspace-name"><span>Name</span>' + editor + controls + '</div>';
}

function workspace_title() {
  const name = esc(workspaceName());
  const content = '<span>' + name + '</span><span class="switch-chevron" aria-hidden="true"></span>';

  const action = actions.push(() => go(5)) - 1;
  return '<h2 class="screen-title"><button class="workspace-heading" data-action="' + action +
    '" aria-haspopup="dialog" aria-label="' + name + ', switch workspace">' + content + '</button></h2>';
}

function screenHeader() {
  if ([1, 11].includes(state.id)) return "";
  if (state.id === 4) return '<div class="screen-toolbar">' + workspace_title() + '</div>';
  const canLeave = !(state.id === 5 && !state.membership[state.workspace]) && state.id !== 4;
  const close = state.id === 9;
  const leading = canLeave && !is_sheet(state.id) ? iconButton(close ? "Close" : "Back", close ? "×" : "‹", back) : "";
  let trailing = "";
  if (state.id === 5) trailing = iconButton("Add workspace", "+", () => pop("Add workspace"));
  if (state.id === 7) trailing = iconButton("Invite device", "+", () => pop("Share invite"));
  if (state.id === 10) trailing = iconButton("New client", "+", () => go(11));
  if (state.id === 12) {
    const trash = '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16m-11 0V4h6v3M6 7l1 13h10l1-13M10 11v5m4-5v5"/></svg>';
    trailing = iconButton("Delete client", trash, () => {
      if (state.pairing === "paired") pop("Delete client?");
      else delete_client();
    });
  }
  const title = state.id === 6 ? "Settings" : screenTitle();
  const title_id = state.id === 12 ? ' id="client-title"' : "";
  let heading = '<h2 class="screen-title"' + title_id + '>' + esc(title) + '</h2>';

  if (state.id === 3) {
    const grant = join_grant();
    if (grant && (grant.admin || grant.tool)) {
      heading = '<div class="client-heading">' + heading + access_badges(grant.admin, grant.tool) + '</div>';
    }
  }
  if (state.id === 2 && state.save_key_state === "failed") {
    heading = toast("Failed to create workspace");
  }
  if (state.id === 12 && state.pairing === "paired") {
    const activity = client_activity(state.entries[state.client]);
    heading = '<div class="client-heading">' + heading + '<small>' + activity + '</small></div>';
  }
  return '<div class="screen-toolbar">' + leading + heading + trailing + '</div>';
}

function changeWorkspace(name, joining = null) {
  saveEntry();
  if (state.membership[state.workspace]) state.spaces[state.workspace] = { other_device_list: state.other_device_list, device_platform: state.device_platform, entries: state.entries, device: state.device, hasDevice: state.hasDevice, deviceAdmin: state.deviceAdmin, deviceTool: state.deviceTool };
  const saved = state.spaces[name];
  state.other_device_list = saved?.other_device_list ?? [];
  state.device_platform = saved?.device_platform || "";
  state.lastAdmin = state.offline = false;
  if (name !== state.workspace) {
    state.draft = "";
    state.selected_device_ids = [];
  }
  state.workspace = name;
  if (joining) {
    state.membership[name] = joining.admin ? "admin" : (joining.tool ? "tool" : "none");
    state.workspaceNames[name] = joining.name;
  }
  state.entries = saved?.entries || Object.create(null);
  state.device = saved?.device || "Office Mac";
  state.hasDevice = saved?.hasDevice ?? false;
  state.deviceAdmin = saved?.deviceAdmin ?? true;
  state.deviceTool = saved?.deviceTool ?? true;
  if (!saved && !joining) setup_local_device();
  if (joining) {
    state.device = joining.device;
    state.device_platform = joining.platform;
    state.deviceAdmin = joining.admin;
    state.deviceTool = joining.tool;
    state.hasDevice = true;
  }
  state.sample_request = null;
  state.client = state.pairing = state.result = "";
  finish(4);
}
const esc = (value) => String(value).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");
function btn(label, fn, primary = false, disabled = false) {
  let n = actions.push(fn) - 1;
  return '<button data-action="' + n + '" class="' + (primary ? "primary" : "") + '" ' + (disabled ? "disabled" : "") + ">" + esc(label) + "</button>";
}
function reset(n) {
  start_key_confirmation();
  state.device_edit = null;
  state.device_platform = "";
  state.application = null;
  state.sample_request = null;
  state.other_device_list = [1, 2, 3].includes(n) ? [] : sample_devices();
  state.membership = [1, 2, 3].includes(n) ? {} : {"Studio": "admin", "Field notes": "admin"};
  state.keyVersionByWorkspace = {};
  state.accessibilityAllowed = false;
  state.blockedDesktop = "";
  state.id = n;
  state.historyList = [];
  state.dialog = state.pairing = state.result = state.draft = state.invite = "";
  state.selected_device_ids = [];
  state.workspace = "Studio";
  state.workspaceNames = {};
  state.nameDraft = null;
  state.device = "Studio Mac";
  state.client = n === 12 || n === 10 ? "Build" : "";
  state.hasDevice = true;
  state.lastAdmin = state.permission = state.adding = state.idleError = state.keyMode = false;
  state.deviceAdmin = state.deviceTool = true;
  state.offered_link = "";
  state.offline = state.used = false;
  state.entries = Object.create(null);
  state.spaces = {};
  
  if (n === 12) state.entries.Build = {device_ids: ["primary", "mini"]};
  if (n === 10) preview_client_list();
  saveEntry();
  render();
}
function go(n) {
  state.nameDraft = null;
  state.historyList.push(state.id);
  state.id = n;
  state.dialog = "";
  render();
}
function exampleSecretKey(proposed = false) {
  const version = (state.keyVersionByWorkspace?.[state.workspace] || 0) + Number(proposed);
  return version ? "sample-key-maple-" + version : "sample-key-cedar";
}

function back() {
  state.nameDraft = null;
  if (state.id === 7 && state.device_edit && state.dialog === "Replace secret key?") {
    save_device_edit();
    return;
  }
  if (state.adding && !state.dialog && [2, 3].includes(state.id)) {
    state.historyList.pop();
    state.id = 5;
    state.adding = false;
    pop("Add workspace");
    return;
  }
  if (state.dialog) {
    state.dialog = "";
    render();
    return;
  }
  state.id = state.historyList.pop() ?? ({ 2: 1, 3: 1, 5: 4, 6: 4, 7: 4, 8: 7, 10: 4, 11: 10, 12: 10 }[state.id] || 0);
  render();
}
function finish(n) {
  state.nameDraft = null;
  state.id = n;
  state.historyList = [];
  state.dialog = "";
  render();
}
const act = (label, fn, primary = false) => btn(label, () => {
  fn();
  render();
}, primary);
const pop = (title) => {
  if (title === "Replace secret key?") start_key_confirmation();
  if (title === "Share invite") {
    state.offered_admin = false;
    state.offered_tool = true;
    refresh_offer();
  }
  state.nameDraft = null;
  state.dialog = title;
  render();
};
const row = (text) => '<div class="row">' + esc(text) + "</div>";
const toast = (text) => '<div class="toast" role="status">' + esc(text) + "</div>";
const field = (label, value, key) => "<label>" + label + '<input data-field="' + key + '" value="' + esc(value) + '"></label>';
function refresh_offer() {
  state.offered_link = sample_invite_url({
    workspace: state.workspace, admin: state.offered_admin, tool: state.offered_tool,
  });
}

function access_description(role) {
  return role === "Admin" ? "Manage workspace devices and clients." :
    "Let clients run commands, copy files, and use the desktop.";
}

function access_badge(role, enabled, toggle) {
  const description = access_description(role);
  const mark = '<span class="badge-mark" aria-hidden="true">' + (enabled ? checkmark : "+") + '</span>';
  const face = '<span class="badge-face">' + mark + role + '</span>';
  if (!toggle) {
    return enabled ? '<span class="access-badge granted" data-role="' + role + '" title="' + description + '">' + face + '</span>' : "";
  }
  const action = actions.push(() => toggle(role, enabled)) - 1;
  return '<button class="access-badge" data-role="' + role + '" data-action="' + action +
    '" aria-pressed="' + enabled + '" title="' + description + '" aria-description="' + description + '">' + face + '</button>';
}

function access_badges(admin, tool, toggle) {
  const badges = access_badge("Admin", admin, toggle) + access_badge("Tool", tool, toggle);
  if (!badges) return "";
  return '<span class="access-badges" role="group" aria-label="Access">' + badges + "</span>";
}

function toggle_offer(role) {
  if (role === "Admin") state.offered_admin = !state.offered_admin;
  else state.offered_tool = !state.offered_tool;
  refresh_offer();
  render();
  view.querySelector('.panel [data-role="' + role + '"]').focus();
}

function copy_field(options) {
  let reset_timer;
  const copy = async () => {
    const code = view.querySelector(".copy-field code");
    const button = code.nextElementSibling;
    try {
      await navigator.clipboard.writeText(options.value);
    } catch {
      if (!code.isConnected) return;
      const selection = window.getSelection();
      selection.selectAllChildren(code);
      if (!document.execCommand("copy")) return;
      selection.removeAllRanges();
    }
    if (!button.isConnected) return;
    clearTimeout(reset_timer);
    button.classList.add("copied");
    button.title = options.copied_label;
    button.setAttribute("aria-label", options.copied_label);
    reset_timer = setTimeout(() => {
      button.classList.remove("copied");
      button.title = options.copy_label;
      button.setAttribute("aria-label", options.copy_label);
    }, 3000);
  };
  const icon = '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="8" y="8" width="12" height="13" rx="2"/><path d="M15 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h3"/></svg>';
  return '<div class="copy-field"><code aria-label="' + options.label + '">' + esc(options.value) +
    '</code>' + iconButton(options.copy_label, icon + checkmark, copy, !options.value) + '</div>';
}

function secret_key_field(value) {
  return copy_field({
    value,
    label: "Secret key",
    copy_label: "Copy secret key",
    copied_label: "Secret key copied",
  });
}

function join_grant() {
  if (state.keyMode) {
    if (state.invite.trim() !== exampleSecretKey()) return null;
    return { workspace: state.workspace, name: workspaceName(), admin: true, tool: false };
  }
  const grant = sample_invite_grant(state.invite);
  return grant && {...grant, name: workspaceName(grant.workspace)};
}

function join_body() {
  const grant = join_grant();
  const note = state.keyMode ? "This device can join without approval." : "A workspace admin needs to approve your request.";
  const credential = grant ? "<p>" + note + "</p>" : field(state.keyMode ? "Secret key" : "Invite link", state.invite, "invite");
  const switch_method = grant ? "" : act(state.keyMode ? "Use an invite" : "Use a secret key", () => {
    state.keyMode = !state.keyMode;
    state.invite = "";
  });
  return credential +
    btn(state.keyMode ? "Link device" : "Request access", () => {
      const selected = join_grant();
      if (!selected) return;
      if (!state.membership[selected.workspace]) {
        state.application = application_preview(selected, state.keyMode ? "approved" : "pending");
      }
      state.invite = "";
      state.keyMode = state.adding = false;
      finish(5);
    }, true, !grant) + switch_method;
}

function is_sheet(id) {
  return sheet.has(id) && (id !== 5 || !!state.membership[state.workspace]);
}

function application_preview(grant, status, remaining_minutes = 10) {
  const request = {...grant, platform: state.platform, status, device: state.platform === "Mac" ? "MacBook" : "iPhone"};
  if (status === "pending") request.expires_at = Date.now() + remaining_minutes * 60_000;
  return request;
}

function workspace_choice(key, grant) {
  const active = key === state.workspace && !!state.membership[key];
  const action = actions.push(() => changeWorkspace(key, grant)) - 1;
  return '<button class="workspace-choice" data-action="' + action + '"' +
    (active ? ' aria-current="true"' : '') + '><span class="workspace-row-name">' + esc(grant?.name ?? workspaceName(key)) + '</span>' +
    (active ? '<span class="workspace-marker" aria-hidden="true">' + checkmark + '</span>' : '') + '</button>';
}

function workspace_role() {
  return state.membership[state.workspace];
}

function workspace_body() {
  const role = workspace_role();
  if (role === "none" || role === "tool") {
    const local = enrolled_devices().find(device => device.id === viewing_device_id());
    const same_platform = local && (local.platform || "Mac") === state.platform;
    const device = same_platform ? local : {device: state.platform === "Mac" ? "Studio Mac" : "iPhone"};
    return device_row({...device, admin: false, tool: role === "tool"}, {read_only: true});
  }
  return btn("Devices", () => go(7)) + btn("Clients", () => go(10)) + btn("Settings", () => go(6));
}

function workspaces_body() {
  const list = Object.keys(state.membership).map(key => workspace_choice(key));
  const request = state.application;
  if (request && !state.membership[request.workspace]) {
    if (request.status === "approved") {
      list.push(workspace_choice(request.workspace, request));
    } else if (request.status === "pending") {
      const dismiss = iconButton("Cancel request", "×", () => {
        state.application = null;
        render();
        view.querySelector('.screen-toolbar [aria-label="Add workspace"]')?.focus();
      });
      list.push('<div class="workspace-choice"><div class="workspace-info"><span class="workspace-row-name">' +
        esc(request.name) + '</span><small>Pending · <time class="request-expiry"></time></small></div>' + dismiss + '</div>');
    }
  }
  return '<div class="workspace-list">' + list.join("") + "</div>";
}

function sample_devices() {
  return [
    {id: "phone", device: "iPhone", platform: "iPhone", admin: true, tool: false, offline: false},
    {id: "mini", device: "Mac mini", admin: false, tool: true, offline: true, minutes_since_contact: 5},
    {id: "test", device: "Test Mac", admin: false, tool: false, offline: true, minutes_since_contact: 2},
  ];
}

function additional_device(id) {
  return state.other_device_list.find(device => device.id === id) ??
    (state.sample_request?.id === id ? state.sample_request : null);
}

function viewing_device_id() {
  if (state.platform === "iPhone" && additional_device("phone")) return "phone";
  return "primary";
}

function setup_local_device() {
  state.device_platform = state.platform;
  state.device = state.platform === "Mac" ? "Studio Mac" : "iPhone";
  state.hasDevice = true;
  state.deviceAdmin = true;
  state.deviceTool = state.platform === "Mac";
}

function enrolled_devices() {
  const device_list = [...state.other_device_list];
  if (state.hasDevice) device_list.unshift({
    id: "primary", device: state.device, platform: state.device_platform,
    offline: state.offline, admin: state.deviceAdmin, tool: state.deviceTool,
  });
  if (state.sample_request?.status === "approved") device_list.push(state.sample_request);
  return device_list;
}

function removing_last_admin() {
  const draft = state.device_edit;
  if (!draft || draft.id !== viewing_device_id() || draft.admin || !state.dialog.startsWith("Remove ")) return false;
  return enrolled_devices().filter(device => device.admin).length === 1;
}

function save_device_edit() {
  const draft = state.device_edit;
  if (!draft?.device.trim()) return;
  const current = enrolled_devices().find(device => device.id === draft.id);
  const removed = ["Admin", "Tool"].filter(role => current[role.toLowerCase()] && !draft[role.toLowerCase()]);
  if (removed.length) return pop("Remove " + removed.join(" and ") + " access?");
  commit_device_edit();
}

function commit_device_edit() {
  const draft = state.device_edit;
  const name = draft.device.trim();
  if (draft.id === "primary") {
    state.device = name;
    state.deviceAdmin = draft.admin;
    state.deviceTool = draft.tool;
  } else {
    Object.assign(additional_device(draft.id), {device: name, admin: draft.admin, tool: draft.tool});
  }
  state.device_edit = null;
  state.dialog = "";
  if (draft.id === viewing_device_id() && !draft.admin) {
    state.lastAdmin = false;
    return leave_device_management();
  }
  render();
  view.querySelector('[data-row="' + draft.id + '"] .icon-button')?.focus();
}

function device_row(device, options = {}) {
  const pending = device.status === "pending";
  const connection = pending ? "pending" : (device.offline ? "offline" : "connected");
  let status = device.offline ? "Offline" : "Connected";
  if (device.offline && device.minutes_since_contact != null) {
    const relative = new Intl.RelativeTimeFormat("en").format(-device.minutes_since_contact, "minute");
    status += " · last seen " + relative;
  }
  if (!options.read_only && device.id === viewing_device_id()) status = "This device";

  const editing = !options.read_only && state.device_edit?.id === device.id;
  const values = editing ? state.device_edit : device;
  const name = editing ? '<input data-field="device-name" aria-label="Device name" enterkeyhint="done" value="' +
    esc(values.device) + '">' : '<span class="device-title">' + esc(device.device) + '</span>';
  const indicator = '<span class="connection ' + connection + '" aria-hidden="true"></span>';
  const decide = approved => {
    if (approved && Date.now() < device.expires_at) device.status = "approved";
    else state.sample_request = null;
    render();
    const focus_target = device.status === "approved" ? '[data-row="' + device.id + '"] > .icon-button' : '[aria-label="Invite device"]';
    view.querySelector(focus_target)?.focus();
  };
  let subtitle = '<span class="device-status">' + esc(status) + '</span>';
  if (pending) {
    const approve = actions.push(() => decide(true)) - 1;
    subtitle = '<div class="request-status"><span class="device-status">Pending</span>' +
      '<button class="approve-request" data-action="' + approve + '">Approve</button></div>';
  }
  const identity = '<div class="device-identity">' + indicator + name + subtitle + '</div>';
  if (options.read_only) {
    const badges = access_badges(device.admin, device.tool);
    return '<article class="device-entry member-device">' + identity + badges + '</article>';
  }
  const toggle = role => {
    const key = role.toLowerCase();
    values[key] = !values[key];
    render();
    view.querySelector('[data-row="' + device.id + '"] [data-role="' + role + '"]').focus();
  };
  const badges = access_badges(values.admin, values.tool, editing ? toggle : null);
  let control;
  if (pending) {
    control = iconButton("Deny request", "×", () => decide(false));
  } else if (editing) {
    control = iconButton("Save changes", checkmark, save_device_edit, !values.device.trim());
  } else {
    control = iconButton("Edit device", "✎", () => {
      state.device_edit = {...device};
      render();
      if (state.platform === "Mac") view.querySelector('[data-field="device-name"]').select();
      else view.querySelector('[aria-label="Save changes"]').focus({preventScroll: true});
    });
  }
  return '<article class="device-entry" data-row="' + device.id + '">' +
    identity + badges + control + (pending ? '<time class="request-expiry"></time>' : "") + '</article>';
}

function compare_devices(left, right) {
  if (Boolean(left.offline) !== Boolean(right.offline)) return left.offline ? 1 : -1;
  if (left.offline) {
    const left_age = left.minutes_since_contact ?? Infinity;
    const right_age = right.minutes_since_contact ?? Infinity;
    if (left_age !== right_age) return left_age - right_age;
  }
  return left.device.localeCompare(right.device, undefined, { sensitivity: "base", numeric: true });
}

function devices_body() {
  const request = state.sample_request;
  const pending = request?.status === "pending";
  const devices = enrolled_devices().sort(compare_devices);
  const incoming = pending ? device_row(request) : "";
  const enrolled = devices.length ? devices.map(device => device_row(device)).join("") : row("No devices");
  return '<div class="device-list">' + incoming + enrolled + '</div>';
}

function workspace_actions() {
  const start = (id) => {
    state.adding = state.dialog === "Add workspace";
    if (id === 2) {
      start_key_confirmation();
    }
    if (id === 3) preview_join("");
    go(id);
  };
  return btn("Create workspace", () => start(2), state.id === 1) + btn("Join workspace", () => start(3));
}

const service_unavailable = "Service unavailable";

function workspace_entry() {
  const message = state.id === 1 && state.idleError ? toast(service_unavailable) : "";
  const placeholder = '<svg aria-hidden="true" width="56" height="56" fill="none" stroke="currentColor">' +
    '<rect x=".5" y=".5" width="55" height="55"/><path d="M1 1L55 55M55 1L1 55"/></svg>';

  return '<div class="welcome">' + message +
    '<h2 class="welcome-brand">' + placeholder + 'Agent</h2>' +
    '<div class="welcome-actions">' + workspace_actions() + '</div></div>';
}

function start_key_confirmation() {
  state.save_key_state = "initial";
  state.acknowledge_at = Date.now() + 3000;
}

function key_confirmation_button(label, confirm) {
  if (state.save_key_state === "initial") {
    return act("I saved my key", () => { state.save_key_state = "ready"; }, true);
  }
  return btn(label, confirm, true);
}

function save_key_body() {
  const notes = '<div class="key-warning"><strong>Keep this key private.</strong>' +
    '<p>Anyone with it can grant Admin access.</p>' +
    '<p>You’ll need it to recover access if you lose your last Admin device.</p></div>';
  const action = key_confirmation_button("Create workspace", create_workspace);
  return secret_key_field(exampleSecretKey()) + notes + action;
}

function create_workspace() {
  if (state.adding) {
    let index = Object.keys(state.membership).length + 1;
    let name = ["Studio", "Field notes"][index - 1] ?? "Workspace " + index;
    while (Object.hasOwn(state.membership, name)) name = "Workspace " + ++index;
    changeWorkspace(name);
  } else {
    state.client = state.pairing = state.result = "";
    state.entries = Object.create(null);
    setup_local_device();
  }
  state.membership[state.workspace] = "admin";
  state.adding = false;
  finish(4);
}

function body() {
  switch (state.id) {
    case 1:
      return workspace_entry();
    case 2: return save_key_body();
    case 3:
      return join_body();
    case 4:
      return workspace_body();
    case 5:
      return workspaces_body();
    case 6:
      return '<div class="settings-content">' + nameEditor() +
        btn("Replace secret key", () => pop("Replace secret key?")) + "</div>";
    case 7:
      return devices_body();
    case 9:
      return mac_settings();
    case 10:
      saveEntry();
      return client_list();
    case 11:
      return new_client_form();
    case 12:
      saveEntry();
      return client_details();
  }
}
function mac_settings() {
  const startup = '<label class="login-setting">Open at login<input type="checkbox" role="switch" ' +
    'data-check="open-at-login"' + (state.open_at_login ? ' checked' : '') + '></label>';
  const permissions = ["Accessibility", "Screen Recording"].map(name => {
    const allowed = name === "Accessibility" ? state.accessibilityAllowed : state.permission;
    const action = actions.push(() => pop(name)) - 1;
    return '<button class="permission-setting" data-action="' + action + '"><span>' + name +
      '</span><span class="status">' + (allowed ? "Allowed" : "Not allowed") + '</span></button>';
  });
  return startup + '<section class="computer-settings"><h3>Computer Use</h3>' + permissions.join("") + '</section>';
}

function overlayContent() {
  switch (state.dialog) {
    case "Share invite":
      return '<div class="invite-options" role="group" aria-label="Access">' +
        '<div>' + access_badge("Admin", state.offered_admin, toggle_offer) + '<span>' + access_description("Admin") + '</span></div>' +
        '<div>' + access_badge("Tool", state.offered_tool, toggle_offer) + '<span>' + access_description("Tool") + '</span></div></div>' +
        invite_qr_code(state.offered_link) +
        copy_field({ value: state.offered_link, label: "Invite link", copy_label: "Copy link", copied_label: "Link copied" });
    case "Replace secret key?":
      return '<strong class="loss-warning">Your old secret key will stop working.</strong>' +
        '<p>Linked devices keep their access.</p>' +
        '<p>Save this new key before continuing.</p>' +
        secret_key_field(exampleSecretKey(true)) +
        key_confirmation_button("Replace key", () => {
          const versions = state.keyVersionByWorkspace;
          versions[state.workspace] = (versions[state.workspace] || 0) + 1;
          state.device_edit = null;
          finish(4);
        });
    case "Accessibility":
    case "Screen Recording":
      return row("System Settings · Privacy & Security") + act("Allow Agent and return", () => {
        if (state.dialog === "Accessibility") state.accessibilityAllowed = true;
        else state.permission = true;
        state.dialog = "";
      });
    case "Delete client?":
      return row(state.client + " will immediately lose access to this workspace.") +
        btn("Delete client", delete_client, true);
    default:
      if (removing_last_admin()) {
        return '<strong class="loss-warning">You will lose access to workspace settings.</strong>' +
          '<p>This is the last Admin device. To add or remove devices again, you’ll need to restore Admin access with the secret key.</p>' +
          (state.dialog.includes("Tool") ? row("Clients will lose access to commands, files, and the desktop on this device.") : "") +
          '<label>Saved secret key<input type="password" autocomplete="off" data-field="verify-removal"></label>' +
          '<small class="key-error" role="alert" hidden>The key doesn’t match.</small>' +
          btn("Replace secret key", () => pop("Replace secret key?")) +
          btn(state.dialog.slice(0, -1), () => {
            const input = view.querySelector('[data-field="verify-removal"]');
            if (input.value.trim() !== exampleSecretKey()) {
              view.querySelector(".key-error").hidden = false;
              input.focus();
              return;
            }
            commit_device_edit();
          }, true, true);
      }
      const messages = [];
      if (state.dialog.includes("Admin")) messages.push(row("This device will lose access to workspace settings and clients."));
      if (state.dialog.includes("Tool")) messages.push(row("Clients will lose access to commands, files, and the desktop on this device."));
      return messages.join("") + btn("Remove access", commit_device_edit);
  }
}

function leave_device_management() {
  const current = enrolled_devices().find(device => device.id === viewing_device_id());
  state.membership[state.workspace] = current?.tool ? "tool" : "none";
  finish(4);
}

function peer() {
  if (state.id === 5 && state.application?.status === "pending") {
    return '<aside class="peer"><small>Admin preview</small><p><a target="_blank" rel="noopener" href="#mac/7/incoming">Open Workspace → Devices</a></p></aside>';
  }
  if (state.id !== 12) return "";
  const entry = state.entries[state.client];
  const target = entry && client_devices(entry)[0];
  const call_device = target ? act("Call " + target.device, () => {
    state.result = target?.offline ? "Device offline" : !target?.tool ? "Access denied · Tool removed" : "hostname → " + target.device.toLowerCase().replaceAll(" ", "-");
    if (target?.tool && !target.offline) {
      entry.last_used = Date.now();
      state.used = true;
    }
  }) : "";
  let ops = state.pairing === "paired" ? call_device + act("Call excluded Mac", () => state.result = "Access denied · Device outside scope") : state.pairing === "pending" ? row("Code · " + entry.code) + row("Waiting for approval") : act("Run the commands", start_pairing, true);
  return '<aside class="peer pane"><small>Client simulation</small><h2>' + (state.pairing === "pending" ? "Browser" : esc(entry.app)) + '</h2>' + ops + (state.blockedDesktop && state.pairing === "paired" ? desktopRecovery() : "") + (state.result ? "<code>" + esc(state.result) + "</code>" : "") + "</aside>";
}
function desktopRecovery() {
  if (state.blockedDesktop === "local" && state.platform === "Mac") {
    if (state.permission) return act("Retry desktop action", () => {
      state.blockedDesktop = "";
      state.result = "Desktop capture complete";
    });
    return row("Agent needs Screen Recording on this Mac.") +
      btn("Open System Settings", () => pop("Screen Recording"));
  }
  return row("Allow Screen Recording for Agent on " + state.device + ".");
}

function previewDevices(present, offline = false) {
  state.hasDevice = present;
  state.deviceAdmin = true;
  state.deviceTool = true;
  state.lastAdmin = false;
  state.selected_device_ids = [];
  state.offline = offline;
}

function previewClients(sample) {
  state.entries = Object.create(null);
  state.client = sample ? "Build" : "";
  state.pairing = sample ? "paired" : "";
  state.used = false;
  state.result = "";
}

function previewPairing(pairing, blocked = "") {
  state.offline = state.used = false;
  state.deviceTool = true;
  if (pairing === "pending") state.entries[state.client].expires_at = Date.now() + 7 * 60_000;
  state.entries[state.client].last_used = pairing === "paired" ? Date.now() : 0;
  state.pairing = pairing;
  state.blockedDesktop = blocked;
  if (blocked === "local") state.permission = false;
  state.result = "";
}

function preview_join(outcome, admin = state.platform === "iPhone") {
  state.keyMode = outcome === "key";
  state.invite = "";
  if (!outcome || state.keyMode) return;
  state.invite = sample_invite_url({workspace: state.workspace, name: workspaceName(), admin, tool: !admin});
}

function preview_application(status, first_workspace = !Object.keys(state.membership).length) {
  state.application = null;
  state.membership = first_workspace ? {} : {Studio: "admin"};
  if (!status) {
    if (!first_workspace) state.membership["Field notes"] = "admin";
    return;
  }
  const workspace = first_workspace ? "Studio" : "Field notes";
  const grant = {workspace, name: workspace, admin: true, tool: false};
  state.application = application_preview(grant, status, 7);
}

function preview_device_list(preset) {
  state.device_edit = null;
  previewDevices(preset !== "empty");
  state.device = "Studio Mac";
  state.other_device_list = ["empty", "last"].includes(preset) ? [] : sample_devices();
  state.lastAdmin = preset === "last";
  state.deviceTool = !state.lastAdmin;
  state.device_platform = "";
  if (state.lastAdmin) {
    setup_local_device();
    state.deviceTool = false;
  }
  state.sample_request = null;
  if (preset === "request") state.sample_request = {
    id: "sample", device: "MacBook", status: "pending", admin: false, tool: true,
    expires_at: Date.now() + 7 * 60_000,
  };
}

function preview_workspace(role) {
  preview_device_list("devices");
  state.membership[state.workspace] = role;
  if (state.platform === "Mac") {
    state.deviceAdmin = role === "admin";
    state.deviceTool = role !== "none";
  } else {
    additional_device("phone").admin = role === "admin";
  }
}

function current_preset() {
  switch (state.id) {
    case 1: return state.idleError ? service_unavailable : screenTitle();
    case 2: return {initial: "Secret key", ready: "Ready to create", failed: "Creation failed"}[state.save_key_state];
    case 3:
      if (state.keyMode) return "Secret key";
      return join_grant() ? "Opened invite" : "Invite link";
    case 4: return {admin: "Admin", tool: "Tool only", none: "Neither role"}[workspace_role()];
    case 5: {
      if (state.dialog === "Add workspace") return state.dialog;
      const application = state.application;
      if (application && state.membership[application.workspace]) return "Workspaces";
      return {pending: "Pending", approved: "Approved"}[application?.status] || "Workspaces";
    }
    case 7:
      if (state.sample_request?.status === "pending") return "Incoming request";
      if (!state.hasDevice) return "Empty list";
      return state.lastAdmin ? "Last Admin" : "Devices";
    case 10:
      if (!Object.keys(state.entries).length) return "Empty list";
      return "Clients";
    case 11: return eligible_devices().length ? "Eligible devices" : "No eligible devices";
    case 12:
      if (state.dialog === "Delete client?") return "Delete client";
      if (state.pairing === "paired" && state.blockedDesktop) {
        return state.blockedDesktop === "local" ? "Desktop blocked on this Mac" : "Desktop blocked on remote Mac";
      }
      return {"": "Unpaired", pending: "Pairing", paired: "Paired"}[state.pairing];
  }
}

function screen_presets() {
  let list = [];
  switch (state.id) {
    case 1:
      list = [
        [screenTitle(), "", () => state.idleError = false],
        [service_unavailable, "startup-error", () => state.idleError = true],
      ];
      break;
    case 2:
      list = [
        ["Secret key", "", () => {
          start_key_confirmation();
        }],
        ["Ready to create", "ready", () => { state.save_key_state = "ready"; }],
        ["Creation failed", "failed", () => { state.save_key_state = "failed"; }],
      ];
      break;
    case 3:
      list = [
        ["Invite link", "", () => preview_join("")],
        ["Opened invite", "opened-invite", () => preview_join("opened")],
        ["Secret key", "secret-key", () => preview_join("key")],
      ];
      break;
    case 4:
      list = [["Admin", "", () => preview_workspace("admin")]];
      list.push(["Tool only", "tool-only", () => preview_workspace("tool")]);
      list.push(["Neither role", "neither", () => preview_workspace("none")]);
      break;
    case 5:
      list = [
        ["Workspaces", "", () => preview_application("")],
        ["Add workspace", "add", () => pop("Add workspace")],
        ["Pending", "pending", () => preview_application("pending")],
        ["Approved", "approved", () => preview_application("approved")],
      ];
      break;
    case 7:
      list = [
        ["Devices", "", () => preview_device_list("devices")],
        ["Last Admin", "last-admin", () => preview_device_list("last")],
        ["Empty list", "empty", () => preview_device_list("empty")],
        ["Incoming request", "incoming", () => preview_device_list("request")],
      ];
      break;
    case 10:
      list = [
        ["Clients", "", preview_client_list],
        ["Empty list", "empty", () => previewClients(false)],
      ];
      break;
    case 11:
      list = [
        ["Eligible devices", "", () => { previewDevices(true); state.other_device_list = sample_devices(); }],
        ["No eligible devices", "no-eligible", () => { previewDevices(false); state.other_device_list = []; }],
      ];
      break;
    case 12:
      list = [
        ["Unpaired", "", () => previewPairing("")],
        ["Pairing", "requested", () => previewPairing("pending")],
        ["Paired", "paired", () => previewPairing("paired")],
        ["Delete client", "delete", () => { previewPairing("paired"); pop("Delete client?"); }],
        ["Desktop blocked on remote Mac", "remote-blocked", () => previewPairing("paired", "remote")],
      ];
      if (state.platform === "Mac") {
        list.push(["Desktop blocked on this Mac", "local-blocked", () => previewPairing("paired", "local")]);
      }
      break;
  }
  return list;
}

function scenarios() {
  const list = screen_presets();
  const active = current_preset();
  const buttons = list.map(([label, , select], index) => {
    const action = actions.push(() => {
      state.dialog = "";
      state.nameDraft = null;
      select();
      render();
    }) - 1;
    const pressed = ' aria-pressed="' + (label === active) + '"';
    const marker = index === 0 ? '<small class="default-marker">Default</small>' : "";
    return '<button data-action="' + action + '"' + pressed + '>' + esc(label) + marker + '</button>';
  });
  return buttons.length ? '<div class="state-picker" role="group" aria-labelledby="state-label"><span id="state-label">States</span>' +
    '<div class="state-options">' + buttons.join("") + "</div></div>" : "";
}
function mini(n) {
  return '<div class="mini ' + (sheet.has(n) ? "sheet-mini" : "screen-mini") + '">' + samples[n].map((s) => "<span>" + s + "</span>").join("") + "</div>";
}
function tile(n) {
  const action = actions.push(() => reset(n)) - 1;
  const type = n === 5 ? "Screen or sheet" : sheet.has(n) ? "Sheet" : "Screen";
  const route = exits[n];
  const capture = '<button class="tile" data-action="'+action+'"><small>'+display_number(n)+' · '+type+
    '</small><strong>'+names[n]+'</strong>'+mini(n)+'</button>';
  if (n === 9) {
    return '<article class="map-card">' + capture + '<div class="edges"><span class="menu-path">Agent → Settings</span></div></article>';
  }
  const links = route.split(" · ").map(edge => {
    const target = Number(edge.split("→ ")[1].split(" ")[0]);
    return btn(edge.replace("→ " + target, "→ " + display_number(target)), () => {
      reset(target);
      if (n === 5 && target === 5) pop("Add workspace");
    });
  }).join("");
  return '<article class="map-card">'+capture+'<div class="edges">'+links+'</div></article>';
}
function display_number(id) { return id > 8 ? id - 1 : id; }

function screenTitle() {
  if (state.id === 3 && join_grant()) return "Join " + join_grant().name;
  if (state.id === 12) return state.client;
  return names[state.id];
}

function update_viewer_header() {
  const map_link = document.querySelector(".back-to-map");
  map_link.href = "#" + state.platform.toLowerCase() + "/map";
  map_link.hidden = !state.id;

  for (const [id, platform] of [["mac", "Mac"], ["phone", "iPhone"]]) {
    document.getElementById(id).setAttribute("aria-pressed", state.platform === platform);
  }

  const picker = document.getElementById("screen-picker");
  if (picker.dataset.platform !== state.platform) {
    picker.replaceChildren(new Option("Map", "0"));
    names.forEach((name, id) => {
      if (!name || (id === 9 && state.platform !== "Mac")) return;
      picker.add(new Option(display_number(id) + " · " + name, id));
    });
    picker.dataset.platform = state.platform;
  }
  picker.value = state.id;

  const link = document.querySelector(".screen-reference");
  const reference = refs[state.id];
  link.hidden = !reference;
  if (reference) link.href = refDir + encodeURIComponent(reference);
  else link.removeAttribute("href");
}

function update_request_countdown() {
  const label = view.querySelector(".request-expiry");
  if (!label) return;

  const workspace_request = state.id === 5;
  const client_request = state.id === 12;
  const request = client_request ? state.entries[state.client] : workspace_request ? state.application : state.sample_request;
  const deadline = request.expires_at;
  const remaining = deadline - Date.now();
  if (remaining <= 0) {
    if (client_request) {
      decide_pairing(false);
    } else if (workspace_request) {
      state.application = null;
      render();
    } else {
      state.sample_request = null;
      if (state.device_edit || state.dialog) label.closest(".device-entry").remove();
      else render();
    }
    record_visit({ replace: true });
    return;
  }

  const show_minutes = remaining > 59_000;
  const unit = show_minutes ? "minute" : "second";
  const unit_ms = show_minutes ? 60_000 : 1_000;
  const count = Math.ceil(remaining / unit_ms);
  const relative = new Intl.RelativeTimeFormat("en").format(count, unit);
  label.textContent = "Expires " + relative;
  label.dateTime = new Date(deadline).toISOString();
  const next_boundary = show_minutes && count === 1 ? 59_000 : (count - 1) * unit_ms;
  const next_tick = remaining - next_boundary;
  request_countdown_timer = setTimeout(update_request_countdown, next_tick);
}

function render() {
  clearTimeout(request_countdown_timer);
  if ([10, 11, 12].includes(state.id)) expire_client_requests();
  actions = [];
  update_viewer_header();
  if (!state.id) {
    const agent_screens = state.platform === "Mac" ? [1, 2, 3, 9] : [1, 2, 3];
    const sections = [
      ["Agent", agent_screens],
      ["Workspace", [4, 5, 6]],
      ["Devices", [7]],
      ["Clients", [10, 11, 12]],
    ];
    view.innerHTML = sections.map(([title, screen_ids]) => {
      const cards = screen_ids.map(tile).join("");
      return '<h2 class="group">' + title + '</h2><div class="grid">' + cards + '</div>';
    }).join("");
    return;
  }
  const os = state.platform;
  let content = '<div class="pane">' + screenHeader() + body() + "</div>";

  const grip = '<button type="button" class="sheet-grip" aria-label="Dismiss sheet"></button>';
  const over = (kind, html) => '<div class="overlay ' + kind + '"><div class="panel pane" role="dialog" aria-modal="true"' + (state.id === 11 && kind === "sheet" ? ' aria-label="New client"' : state.id === 12 && kind === "sheet" ? ' aria-labelledby="client-title"' : "") + '>' + (([3, 5, 6, 11, 12].includes(state.id) || state.dialog === "Share invite") && kind === "sheet" || state.dialog === "Delete client?" ? "" : "<small>" + kind + "</small>") + (kind === "sheet" ? grip : "") + html + "</div></div>";
  const adding_workspace = state.dialog === "Add workspace";
  if (is_sheet(state.id)) {
    let parent = [11, 12].includes(state.id) ? 10 : 4;
    const background = parent === 4 ?
      '<div class="pane"><div class="screen-toolbar">' + workspace_title() + '</div>' + workspace_body() + '</div>' :
      '<div class="pane"><h2>Clients</h2>' + client_list() + "</div>";
    // Add workspace replaces the switcher over the same parent.
    if (state.id === 3 && !state.membership[state.workspace]) {
      const welcome = '<div class="pane">' + workspace_entry() + '</div>';
      content = '<div class="under" inert aria-hidden="true">' + welcome + '</div>' + over("sheet", content);
    } else if (adding_workspace) content = background;
    else content = '<div class="under" inert aria-hidden="true">' + background + "</div>" + over("sheet", content);
  }
  if (adding_workspace) {
    const kind = os === "iPhone" ? "sheet" : "dialog";
    content = '<div class="under" aria-hidden="true" inert>' + content + '</div>' +
      '<div class="overlay ' + kind + '"><div class="panel pane add-workspace" role="dialog" ' +
      'aria-modal="true" aria-label="Add workspace">' + (kind === "sheet" ? grip : "") + workspace_actions() +
      (kind === "dialog" ? btn("Cancel", back) : "") + '</div></div>';
  } else if (state.dialog) {
    const invite = state.dialog === "Share invite";
    const replacing = state.dialog === "Replace secret key?";
    let heading = "<h2>" + state.dialog + "</h2>";
    if (replacing || removing_last_admin()) {
      const saving_key = replacing && state.save_key_state === "initial";
      const style = saving_key ? "caution" : "caution destructive-title";
      heading = '<h2 class="' + style + '">Caution</h2>';
    }
    if (state.dialog === "Delete client?") heading = '<h2 class="destructive-title">Delete ' + esc(state.client) + '?</h2>';
    if (invite) heading = '<div class="screen-toolbar">' + "<h2>Invite to " + esc(workspaceName()) + "</h2></div>";
    const panel = heading + overlayContent() + (invite ? "" : btn("Cancel", back));
    content = '<div class="under" aria-hidden="true" inert>' + content + "</div>" + over(invite ? "sheet" : "dialog", panel);
  }
  const agentMenu = os === "Mac" && !state.dialog
    ? '<details class="agent-menu"><summary>Agent</summary>' + btn("Settings", () => { if (state.id !== 9) go(9); else render(); }) + '</details>'
    : "";
  const frame_class = os === "iPhone" ? "frame iphone" : "frame";
  const frame = '<article class="' + frame_class + '"><div class="bar">' + (agentMenu || "Agent") +
    '</div><div class="surface">' + content + '</div></article>';
  view.innerHTML = scenarios() + '<div class="stage">' + frame + peer() + '</div>';
  const replacing = state.dialog === "Replace secret key?";
  if ((state.id === 2 || replacing) && state.save_key_state === "initial") {
    const delay = state.acknowledge_at - Date.now();
    if (delay > 0) {
      const button = view.querySelector(replacing ? ".dialog button.primary" : ".pane button.primary");
      button.disabled = true;
      setTimeout(() => { button.disabled = false; }, delay);
    }
  }
  update_request_countdown();
}
function discard_inline_edit(editor) {
  if (state.nameDraft == null || !editor?.isConnected) return;
  state.nameDraft = null;
  editor.outerHTML = nameEditor();
}

function discard_device_edit(target) {
  if (!state.device_edit || state.dialog || state.id !== 7) return;
  const row = view.querySelector('[data-row="' + state.device_edit.id + '"]');
  if (!row || row.contains(target)) return;
  const device = enrolled_devices().find(device => device.id === state.device_edit.id);
  state.device_edit = null;
  row.outerHTML = device_row(device);
  record_visit({replace: true});
}

document.addEventListener("pointerdown", event => {
  discard_device_edit(event.target);
  const editor = view.querySelector(".name-editor:has([data-field=name])");
  if (editor && !editor.contains(event.target)) discard_inline_edit(editor);
});
view.addEventListener("focusout", event => {
  if (event.relatedTarget) discard_device_edit(event.relatedTarget);
  const editor = event.target.closest(".name-editor");
  if (editor && event.relatedTarget && !editor.contains(event.relatedTarget)) discard_inline_edit(editor);
});

function dismiss_sheet() {
  back();
  record_visit();
}

let sheet_swipe;
view.addEventListener("touchstart", event => {
  sheet_swipe = null;
  const panel = event.target.closest(".sheet > .panel");
  if (!panel || panel.scrollTop > 0 || event.touches.length !== 1) return;
  if (event.target.closest("button, input, label, a, code")) return;
  const touch = event.touches[0];
  sheet_swipe = { panel, x: touch.clientX, y: touch.clientY };
}, {passive: true});
view.addEventListener("touchcancel", () => { sheet_swipe = null; });
view.addEventListener("touchend", event => {
  const start = sheet_swipe;
  sheet_swipe = null;
  if (!start || !start.panel.isConnected || event.touches.length) return;
  const touch = event.changedTouches[0];
  const down = touch.clientY - start.y;
  if (down > 64 && down > Math.abs(touch.clientX - start.x) * 2) {
    if (event.cancelable) event.preventDefault();
    dismiss_sheet();
  }
}, {passive: false});

let grip_start;
view.addEventListener("pointerdown", event => {
  if (!event.isPrimary || !event.target.matches(".sheet-grip")) return;
  grip_start = event.clientY;
  event.target.setPointerCapture(event.pointerId);
});
view.addEventListener("pointercancel", () => { grip_start = undefined; });
view.addEventListener("pointerup", event => {
  if (!event.isPrimary || grip_start === undefined) return;
  const distance = event.clientY - grip_start;
  grip_start = undefined;
  if (distance > 40 && event.target.matches(".sheet-grip")) dismiss_sheet();
});

view.onclick = (e) => {
  if (e.target.matches(".sheet-grip, .overlay.sheet")) {
    dismiss_sheet();
    return;
  }
  let b = e.target.closest("button[data-action]");
  if (!b) return;
  actions[Number(b.dataset.action)]();
  record_visit();
};
view.onchange = (e) => {
  const id = e.target.dataset.deviceChoice;
  if (id) {
    state.selected_device_ids = state.selected_device_ids.filter(value => value !== id);
    if (e.target.checked) state.selected_device_ids.push(id);
    view.querySelector(".panel button.primary").disabled = !can_create_client();
    record_visit({replace: true});
    return;
  }
  let k = e.target.dataset.check;
  if (k) {
    if (k === "open-at-login") {
      state.open_at_login = e.target.checked;
      record_visit({replace: true});
      return;
    }
    render();
    record_visit({ replace: true });
  }
};
view.oninput = (e) => {
  let k = e.target.dataset.field;
  if (!k) return;
  if (k === "verify-removal") {
    view.querySelector(".panel .primary").disabled = !e.target.value.trim();
    view.querySelector(".key-error").hidden = true;
    return;
  }
  if (k === "device-name") {
    state.device_edit.device = e.target.value;
    view.querySelector('[aria-label="Save changes"]').disabled = !e.target.value.trim();
    return;
  }
  if (k === "name") {
    state.nameDraft = e.target.value;
    view.querySelector('.name-editor [aria-label="Save name"]').disabled = !state.nameDraft.trim();
  }
  if (k === "draft") {
    state.draft = e.target.value;
    view.querySelector("[data-duplicate]").hidden = !Object.hasOwn(state.entries, state.draft.trim());
  }
  if (k === "invite") {
    state.invite = e.target.value;
    if (join_grant()) render();
  }
  if (k === "draft" || k === "invite") {
    const b = view.querySelector(".pane button.primary");
    if (b) b.disabled = k === "draft" ? !can_create_client() : !join_grant();
  }
  record_visit({ replace: true });
};
document.getElementById("screen-picker").onchange = event => {
  reset(Number(event.target.value));
  record_visit();
};
for (const [el, p] of [["mac", "Mac"], ["phone", "iPhone"]]) document.getElementById(el).onclick = () => {
  if (state.platform !== p && state.id === 7 && !state.dialog) state.device_edit = null;
  if (state.platform !== p && state.id === 7 && state.lastAdmin && !state.dialog) {
    state.platform = p;
    preview_device_list("last");
  }
  state.platform = p;
  if (state.id === 9 && p === "iPhone") {
    state.dialog = "";
    back();
  }
  if (state.blockedDesktop === "local" && p === "iPhone") state.blockedDesktop = "remote";
  render();
  record_visit();
};

document.onkeydown = (e) => {
  if (state.device_edit && state.id === 7 && !state.dialog && !e.isComposing) {
    if (e.key === "Escape") {
      const id = state.device_edit.id;
      state.device_edit = null;
      render();
      view.querySelector('[data-row="' + id + '"] .icon-button').focus();
    } else if (e.key === "Enter" && e.target.dataset?.field === "device-name") {
      save_device_edit();
    } else return;
    e.preventDefault();
    record_visit();
    return;
  }
  if (state.nameDraft != null && !state.dialog && !e.isComposing) {
    if (e.key === "Escape" || (e.key === "Enter" && e.target.dataset?.field === "name")) {
      e.preventDefault();
      finishNameEdit(e.key === "Enter");
      record_visit();
      return;
    }
  }
  if (e.key !== "Escape" || !state.id) return;
  back();
  record_visit();
};

// A visit includes the simulated devices and client so both sides of a flow travel together.
function record_visit(options = {}) {
  const previous = history.state?.wireframe;
  const snapshot = { ...state };
  if (state.keyMode) snapshot.invite = "";
  snapshot.nameDraft = null;

  const preset = screen_presets().find(([label]) => label === current_preset());
  let variant = preset?.[1] || "";
  if (state.dialog === "Share invite") variant = "invite";
  if (state.id === 12 && state.dialog === "Delete client?") variant = "delete";
  if (state.id === 6 && state.dialog === "Replace secret key?") variant = "replace-key";
  if (state.id === 3 && variant === "opened-invite") {
    const grant = join_grant();
    if (grant.admin && !grant.tool) variant = "admin-invite";
  }
  let route = "#" + state.platform.toLowerCase() + "/" + (state.id || "map");
  if (variant) route += "/" + variant;
  if (state.id === 5 && !Object.keys(state.membership).length) route += "?first";
  if (location.hash === route && JSON.stringify(previous) === JSON.stringify(snapshot)) return;
  if (options.replace) history.replaceState({ wireframe: snapshot }, "", route);
  else history.pushState({ wireframe: snapshot }, "", route);
}

function open_visit(saved) {
  if (saved?.wireframe) {
    state = {...state, device_edit: null, ...structuredClone(saved.wireframe)};
    if (["denied", "expired"].includes(state.pairing)) state.pairing = "";
    if (!saved.wireframe.selected_device_ids) state.selected_device_ids = saved.wireframe.allowed ? ["primary"] : [];
    for (const entry of Object.values(state.entries)) {
      if (["denied", "expired"].includes(entry.pairing)) entry.pairing = "";
      entry.device_ids ??= ["primary"];
      if (!["Codex", "Claude"].includes(entry.app)) entry.app = "Codex";
      if (entry.pairing === "pending") entry.expires_at ??= Date.now() + 7 * 60_000;
    }
    if (["denied", "expired"].includes(state.application?.status)) state.application = null;
    // Older visits displayed the proposed replacement on the workspace creation screen.
    if (state.id === 2 && saved.wireframe.replacing) {
      state.id = state.device_edit ? 7 : 6;
      state.dialog = "Replace secret key?";
    }
    if (state.dialog === "Replace secret key?") start_key_confirmation();
    delete state.replacing;
    if (state.dialog.startsWith("Remove ") && !state.device_edit) state.dialog = "";
    if (!saved.wireframe.other_device_list && state.id === 7 && state.hasDevice && !state.lastAdmin) {
      state.other_device_list = sample_devices();
      state.deviceAdmin = state.deviceTool = true;
      state.offline = false;
    }
    if (state.id === 8) state.id = 7;
    // Older saved previews used a text label for the Mac mini’s last contact.
    const mini = additional_device("mini");
    if (mini?.offline && mini.minutes_since_contact == null) mini.minutes_since_contact = 5;
    const old_example = additional_device("air");
    if (old_example) Object.assign(old_example, sample_devices()[0]);
    if (state.lastAdmin && !state.device_platform) {
      setup_local_device();
      state.deviceTool = false;
    }
    for (const request of [state.application, state.sample_request]) {
      if (request?.status === "pending" && !request.expires_at) request.expires_at = Date.now() + 7 * 60_000;
    }
    state.nameDraft = null;
    // Structured cloning turns null-prototype dictionaries into ordinary objects.
    state.entries = Object.assign(Object.create(null), state.entries);
    for (const space of Object.values(state.spaces)) {
      space.entries = Object.assign(Object.create(null), space.entries);
    }
    render();
    record_visit({ replace: true });
    return;
  }

  const [path, context] = location.hash.split("?");
  const route = /^#(mac|iphone)\/(map|[1-9]|1[0-2])(?:\/([a-z-]+))?$/.exec(path);
  state.platform = route?.[1] === "iphone" ? "iPhone" : "Mac";
  const requested = Number(route?.[2]) === 8 ? 7 : Number(route?.[2]) || 0;
  reset(requested === 9 && state.platform === "iPhone" ? 0 : requested);
  if (state.id === 5 && context === "first") state.membership = {};

  const variant = route?.[3];
  const preset = screen_presets().find(([, slug]) => slug === variant);
  if (preset) {
    preset[2]();
  } else if (variant === "invite" && requested === 7) {
    pop("Share invite");
  } else if (variant === "replace-key" && requested === 6) {
    pop("Replace secret key?");
  } else if (variant === "admin-invite" && requested === 3) {
    preview_join("opened", true);
  }
  render();
  record_visit({ replace: true });
}

window.addEventListener("popstate", event => open_visit(event.state));
open_visit(history.state);
