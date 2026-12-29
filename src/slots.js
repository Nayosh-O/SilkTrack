// Écran de sélection d'un emplacement de sauvegarde.

const { invoke } = window.__TAURI__.core;
const { open } = window.__TAURI__.dialog;
const { listen } = window.__TAURI__.event;

const foldersNav = document.getElementById("folders");
const slotsList = document.getElementById("slots");
const message = document.getElementById("message");

// Dossier affiché et numéro de l'emplacement sélectionné.
let currentPath = null;
let selected = null;

function element(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function showMessage(text) {
  message.textContent = text;
  message.hidden = !text;
}

function formatPlayTime(seconds) {
  const minutes = Math.floor(seconds / 60);
  return `${Math.floor(minutes / 60)}h ${String(minutes % 60).padStart(2, "0")}m`;
}

function profileContent(profile, place) {
  const stats = element("span", "stats");

  const masks = element("span", "masks");
  masks.setAttribute("aria-label", `${profile.max_health} masques`);
  for (let i = 0; i < profile.max_health; i++) masks.append(element("i"));

  const resources = element("span", "resources");
  resources.append(
    element("span", "silk", `Soie ${profile.silk_max}`),
    element("span", "rosaries", `${profile.rosaries} rosaires`),
    element("span", "shards", `${profile.shell_shards} éclats`),
  );
  stats.append(masks, resources);

  const summary = element("span", "summary");
  summary.append(
    element("strong", "completion", `${Math.floor(profile.completion)}%`),
    element("span", "time", formatPlayTime(profile.play_time)),
    element("span", "place", place),
  );
  return [stats, summary];
}

function slotCard(slot, number) {
  const card = element("button", "card");
  card.type = "button";
  card.append(element("span", "number", number));

  if (slot === null) {
    card.classList.add("empty");
    card.disabled = true;
    card.append(element("span", "label", "Nouvelle partie"));
  } else if (slot.status === "error") {
    card.disabled = true;
    card.append(element("span", "label", slot.message));
  } else {
    card.setAttribute("aria-pressed", String(number === selected));
    card.append(...profileContent(slot.profile, slot.place));
    card.addEventListener("click", () => {
      selected = number;
      for (const other of slotsList.querySelectorAll("[aria-pressed]")) {
        other.setAttribute("aria-pressed", String(other === card));
      }
      openDashboard(slot);
    });
  }

  const item = element("li");
  item.append(card);
  return item;
}

function showSlots(folder) {
  showMessage("");
  updateDashboard(folder.slots[selected - 1]);
  slotsList.replaceChildren(
    ...folder.slots.map((slot, i) => slotCard(slot, i + 1)),
  );
}

// Relit le dossier affiché ; sans dossier, relance la détection.
async function refresh() {
  if (currentPath === null) {
    await start();
    return;
  }
  const folder = await invoke("read_folder", { path: currentPath });
  if (folder === null) {
    slotsList.replaceChildren();
    updateDashboard(null);
    showMessage("Aucune sauvegarde dans ce dossier");
  } else {
    showSlots(folder);
  }
}

// Affiche un dossier et surveille ses sauvegardes.
async function showFolder(path) {
  currentPath = path;
  selected = null;
  let watched = true;
  try {
    await invoke("watch_folder", { path });
  } catch {
    watched = false;
  }
  await refresh();
  if (!watched) showMessage("Actualisation automatique indisponible");
}

// Boutons de choix, seulement si plusieurs dossiers Steam ont des sauvegardes.
function showFolders(folders) {
  const buttons = folders.map((folder) => {
    const button = element("button", "folder", `Dossier ${folder.name}`);
    button.type = "button";
    button.title = folder.path;
    button.addEventListener("click", () => {
      for (const other of buttons) {
        other.setAttribute("aria-pressed", String(other === button));
      }
      showFolder(folder.path);
    });
    button.setAttribute("aria-pressed", "false");
    return button;
  });
  foldersNav.replaceChildren(...buttons);
  foldersNav.hidden = false;
}

async function chooseFolder() {
  const path = await open({ directory: true });
  if (path === null) return;

  if ((await invoke("read_folder", { path })) === null) {
    showMessage("Aucune sauvegarde dans ce dossier");
    return;
  }
  foldersNav.hidden = true;
  await showFolder(path);
}

async function start() {
  const folders = await invoke("detect_folders");
  if (folders.length === 0) {
    showMessage("Aucune sauvegarde trouvée");
  } else if (folders.length === 1) {
    await showFolder(folders[0].path);
  } else {
    showMessage("");
    showFolders(folders);
  }
}

document.getElementById("choose").addEventListener("click", chooseFolder);
document.getElementById("quit").addEventListener("click", () => invoke("quit"));
document.getElementById("refresh").addEventListener("click", refresh);
listen("save-changed", refresh);
start();
