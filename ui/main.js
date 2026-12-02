const { invoke } = window.__TAURI__.core;

const toggles = ["enabled", "hide_on_pause", "show_button", "show_cover"];
const el = (id) => document.getElementById(id);
let config;

async function load() {
  config = await invoke("get_config");
  for (const key of toggles) el(key).checked = config[key];
  el("status_line").value = config.status_line;
  el("autostart").checked = await invoke("get_autostart");
  syncCover();
}

// Apple's terms allow covers only next to the Apple Music link.
function syncCover() {
  el("show_cover").disabled = !el("show_button").checked;
}

function save() {
  syncCover();
  for (const key of toggles) config[key] = el(key).checked;
  config.status_line = el("status_line").value;
  invoke("set_config", { config });
}

async function refreshStatus() {
  const s = await invoke("get_status");
  let text;
  if (s.client_id_missing) text = "Discord-App-ID fehlt";
  else if (!s.discord) text = "Discord nicht gefunden – läuft die Discord-App?";
  else if (s.track) text = `Verbunden mit Discord · ${s.playing ? "Läuft" : "Pausiert"}: ${s.track}`;
  else text = "Verbunden mit Discord · Apple Music spielt gerade nichts";
  el("status-text").textContent = text;
  el("status").classList.toggle("ok", s.discord && !s.client_id_missing);
}

for (const key of [...toggles, "status_line"]) el(key).addEventListener("change", save);

el("autostart").addEventListener("change", async (e) => {
  try {
    await invoke("set_autostart", { enabled: e.target.checked });
  } catch {
    e.target.checked = !e.target.checked;
  }
});

load();
refreshStatus();
setInterval(refreshStatus, 3000);
