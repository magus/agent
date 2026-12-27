// Client fixtures belong to this workspace. Device selections use stable device IDs.
function client_list() {
  const names = Object.keys(state.entries);
  if (!names.length) return row("No clients");
  names.sort((left, right) => {
    const a = state.entries[left];
    const b = state.entries[right];
    const request_order = Number(b.pairing === "pending") - Number(a.pairing === "pending");
    return request_order || (b.last_used || 0) - (a.last_used || 0) || left.localeCompare(right);
  });
  return '<div class="client-list">' + names.map(name => {
    const entry = state.entries[name];
    let status = "Unpaired";
    if (entry.pairing === "pending") status = "Pairing · " + entry.code;
    if (entry.pairing === "paired") status = client_activity(entry) || "Paired";
    const open = actions.push(() => selectEntry(name)) - 1;
    return '<button class="workspace-choice client-choice" data-action="' + open + '">' +
      '<span class="workspace-info"><strong>' + esc(name) + '</strong><small>' + status +
      '</small></span><span class="client-chevron" aria-hidden="true">›</span></button>';
  }).join("") + '</div>';
}

function client_activity(entry) {
  if (!entry.last_used) return "";
  const minutes = Math.max(0, Math.floor((Date.now() - entry.last_used) / 60_000));
  if (!minutes) return "Last seen just now";
  const relative = new Intl.RelativeTimeFormat("en");
  if (minutes < 60) return "Last seen " + relative.format(-minutes, "minute");
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return "Last seen " + relative.format(-hours, "hour");
  return "Last seen " + relative.format(-Math.floor(hours / 24), "day");
}

function new_client_form() {
  const device_list = allowed_device_list(eligible_devices(), { editable: true });
  const duplicate = Object.hasOwn(state.entries, state.draft.trim());
  const name_field = '<div class="client-name"><label for="client-name">Name</label>' +
    '<input id="client-name" data-field="draft" value="' +
    esc(state.draft) + '"></div>';
  return name_field +
    '<small data-duplicate' + (duplicate ? "" : " hidden") + '>A client already uses this name.</small>' +
    device_list +
    btn("Create", create_client, true, !can_create_client());
}

function allowed_device_list(devices, options = {}) {
  const heading = '<fieldset class="allowed-devices"><legend>Allowed devices</legend>';
  if (options.editable && !devices.length) {
    return heading + '<p class="device-list-note">No eligible devices.<br>Invite a device with Tool access.</p></fieldset>';
  }
  const rows = devices.map(device => {
    const name = '<span>' + esc(device.device) + '</span>';
    if (!options.editable) return '<li class="device-choice">' + name + '</li>';
    const checked = state.selected_device_ids.includes(device.id) ? " checked" : "";
    const toggle = '<input type="checkbox" data-device-choice="' + esc(device.id) + '"' + checked + '>';
    return '<li><label class="device-choice">' + name + toggle + '</label></li>';
  });
  if (!rows.length) rows.push('<li class="device-choice">None</li>');
  return heading + '<ul>' + rows.join("") + '</ul></fieldset>';
}

function eligible_devices() {
  return enrolled_devices().filter(device => device.tool && device.platform !== "iPhone").sort(compare_devices);
}

function can_create_client() {
  const name = state.draft.trim();
  return Boolean(name) && !Object.hasOwn(state.entries, name);
}

function create_client() {
  if (!can_create_client()) return;
  saveEntry();
  state.client = state.draft.trim();
  state.entries[state.client] = {
    id: crypto.randomUUID(),
    device_ids: eligible_devices().filter(device => state.selected_device_ids.includes(device.id)).map(device => device.id),
  };
  state.draft = "";
  state.selected_device_ids = [];
  state.used = false;
  state.blockedDesktop = state.pairing = state.result = "";
  saveEntry();
  state.historyList = [4, 10];
  state.id = 12;
  render();
}

function client_details() {
  const entry = state.entries[state.client];
  const devices = client_devices(entry).sort(compare_devices);
  const scope = allowed_device_list(devices);
  const app = '<div class="client-fact"><span>App</span>' + esc(entry.app) + '</div>';
  let content;
  if (state.pairing === "pending") {
    const match = '<strong class="pairing-code">' + entry.code + '</strong>' +
      '<span>Compare with the code in your browser.</span>';
    const decide = '<div class="pairing-decisions">' + btn("Approve", () => decide_pairing(true), true) +
      btn("Deny", () => decide_pairing(false)) + '</div>';
    const countdown = '<time class="request-expiry"></time>';
    content = '<div class="pairing-check">' + match + decide + countdown + '</div>' + app + scope;
  } else if (state.pairing === "paired") {
    content = app + scope;
  } else {
    content = '<div class="pairing-command">' + sign_in_steps(entry) + '</div>' + scope;
  }
  return '<div class="client-details">' + content + '</div>';
}

function sign_in_steps(entry) {
  const address = "https://agent.example/mcp/" + entry.id;
  const commands_by_app = {
    Codex: ["codex mcp add agent --url " + address, "codex mcp login agent"],
    Claude: ["claude mcp add --transport http agent " + address, "claude mcp login agent"],
  };
  const choices = Object.keys(commands_by_app).map(app => {
    const choose = () => {
      entry.app = app;
      render();
      view.querySelector(".app-choice [aria-pressed=true]").focus();
    };
    const action = actions.push(choose) - 1;
    return '<button type="button" data-action="' + action + '" aria-pressed="' + (app === entry.app) + '">' + app + '</button>';
  });
  return '<div class="app-choice platform-switch" role="group" aria-label="App">' + choices.join("") + '</div>' +
    '<p>Run these in your terminal, in order.</p>' + copy_field({
      value: commands_by_app[entry.app].join("\n"), label: entry.app + " commands",
      copy_label: "Copy commands", copied_label: "Commands copied",
    });
}

function delete_client() {
  delete state.entries[state.client];
  state.client = "";
  state.pairing = "";
  state.result = "";
  finish(10);
}

function client_devices(entry) {
  return enrolled_devices().filter(device => entry.device_ids.includes(device.id));
}

function decide_pairing(approve) {
  const entry = state.entries[state.client];
  const expired = Date.now() >= entry.expires_at;
  state.pairing = approve && !expired ? "paired" : "";
  if (state.pairing === "paired") entry.last_used = Date.now();
  state.result = approve ? "Paired" : "Pairing denied";
  if (expired) state.result = "Code expired";
  saveEntry();
  render();
}

function start_pairing() {
  const entry = state.entries[state.client];
  entry.expires_at = Date.now() + 10 * 60_000;
  state.pairing = "pending";
  state.result = "";
  saveEntry();
}

function preview_client_list() {
  previewClients(true);
  saveEntry();
  const build = state.entries.Build;
  build.last_used = Date.now() - 2 * 60_000;
  state.entries.Deploy = {...build, id: "f87cecd5-5dc4-453b-8caa-79a9ff61f5cc",
    pairing: "pending", code: "0916", app: "Claude", last_used: 0, expires_at: Date.now() + 7 * 60_000};
  state.entries.Docs = {...build, id: "ab28bc24-a5af-4f17-851a-b8b9407fd9fe", pairing: "", last_used: 0};
  state.entries.Tests = {...build, id: "09889952-cb9b-4276-bd46-9ddbea5e57ad", app: "Codex", last_used: Date.now() - 3_600_000};
}

function expire_client_requests() {
  let next = Infinity;
  for (const [name, entry] of Object.entries(state.entries)) {
    if (entry.pairing !== "pending") continue;
    const remaining = entry.expires_at - Date.now();
    if (remaining > 0) {
      next = Math.min(next, remaining);
      continue;
    }
    entry.pairing = "";
    entry.result = "Code expired";
    if (state.client === name && state.pairing === "pending") {
      state.pairing = entry.pairing;
      state.result = entry.result;
    }
  }
  if (state.id === 10 && Number.isFinite(next)) {
    request_countdown_timer = setTimeout(() => {
      render();
      record_visit({replace: true});
    }, next);
  }
}
