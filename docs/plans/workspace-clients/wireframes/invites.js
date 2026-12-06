// Each example URL always opens the same workspace and access preview.
const sample_invite_list = [
  ["Studio", false, false, "7545fdd7-c321-4d3e-aa56-e59c6404c694"],
  ["Field notes", false, false, "6efe95be-f908-4569-b622-695d2e029d41"],
  ["Studio", false, true, "8998f0e3-6188-4279-91ba-3f684012c731"],
  ["Studio", true, false, "3e5446a3-34cd-4258-afca-60d391da9e89"],
  ["Studio", true, true, "85b16af2-71bf-4600-b191-7c7de92a4437"],
  ["Field notes", false, true, "0872003c-c5ec-4c06-970e-dae852d6986c"],
  ["Field notes", true, false, "48662edf-d97e-439c-82ab-f963a9b42751"],
  ["Field notes", true, true, "8235473e-8fef-4348-b161-5a28f866d35c"],
].map(([workspace, admin, tool, id]) => ({workspace, admin, tool, url: "agent://workspace/invite/" + id}));

function sample_invite_url(grant) {
  const known = sample_invite_list.find(sample => sample.workspace === grant.workspace &&
    sample.admin === grant.admin && sample.tool === grant.tool);
  if (known) return known.url;

  // Numbered workspaces are examples created through the switcher.
  const number = /^Workspace (\d+)$/.exec(grant.workspace)?.[1];
  if (!number) return "";
  const access = Number(grant.admin) * 2 + Number(grant.tool);
  return "agent://workspace/invite/fedced00-0000-4000-800" + access + "-" + number.padStart(12, "0");
}

function sample_invite_grant(url) {
  const link = url.trim();
  const known = sample_invite_list.find(sample => sample.url === link);
  if (known) return known;

  const match = /^agent:\/\/workspace\/invite\/fedced00-0000-4000-800([0-3])-(\d{12})$/.exec(link);
  if (!match) return null;
  const access = Number(match[1]);
  return {workspace: "Workspace " + Number(match[2]), admin: access >= 2, tool: access % 2 === 1};
}

function invite_qr_code(url) {
  if (!url) return "";

  const automatic_version = 0;
  const medium_error_correction = 0;
  const code = new QRCode(automatic_version, medium_error_correction);
  code.addData(url);
  code.make();

  const size = code.getModuleCount();
  const quiet_zone = 4;
  const extent = size + 2 * quiet_zone;
  const square_list = [];
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      if (code.isDark(y, x)) square_list.push(`M${x},${y}h1v1h-1z`);
    }
  }

  return `<svg class="invite-qr" role="img" aria-label="Invite QR code"
    viewBox="-${quiet_zone} -${quiet_zone} ${extent} ${extent}" shape-rendering="crispEdges">
    <path fill="black" d="${square_list.join("")}"/></svg>`;
}
