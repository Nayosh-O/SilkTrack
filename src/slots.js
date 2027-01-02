// Écran de sélection d'un emplacement de sauvegarde.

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
  masks.setAttribute("aria-label", t("slot.masks", profile.max_health));
  for (let i = 0; i < profile.max_health; i++) masks.append(element("i"));

  const resources = element("span", "resources");
  resources.append(
    element("span", "silk", t("slot.silk", profile.silk_max)),
    element("span", "rosaries", t("slot.rosaries", profile.rosaries)),
    element("span", "shards", t("slot.shards", profile.shell_shards)),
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

// `fileName` : carte unique d'un fichier choisi, qui remplace le numéro de l'emplacement.
function slotCard(slot, number, fileName) {
  const card = element("button", "card");
  card.type = "button";
  if (fileName) {
    card.append(element("span", "file-name", t("slot.file", fileName)));
  } else {
    card.append(element("span", "number", number));
  }

  if (slot === null) {
    card.classList.add("empty");
    card.disabled = true;
    card.append(element("span", "label", t("slot.new_game")));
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
    ...folder.slots.map((slot, i) => slotCard(slot, i + 1, folder.file ? folder.name : null)),
  );
}

// Relit le dossier affiché ; sans dossier, relance la détection.
async function refresh() {
  if (currentPath === null) {
    await start();
    return;
  }
  const folder = await invoke("read_path", { path: currentPath, lang });
  if (folder === null) {
    slotsList.replaceChildren();
    updateDashboard(null);
    showMessage(t("message.no_save_here"));
  } else {
    showSlots(folder);
  }
}

// Affiche un dossier, ou un fichier seul, et surveille ses sauvegardes.
async function showFolder(path) {
  currentPath = path;
  selected = null;
  let watched = true;
  try {
    await invoke("watch_path", { path });
  } catch {
    watched = false;
  }
  await refresh();
  if (!watched) showMessage(t("message.no_watch"));
}

// Boutons de choix, seulement si plusieurs dossiers Steam ont des sauvegardes.
function showFolders(folders) {
  const buttons = folders.map((folder) => {
    const button = element("button", "folder", t("folder", folder.name));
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

// Ouvre un dossier ou un fichier choisi par le joueur.
// S'il ne contient pas de sauvegarde lisible, l'affichage ne change pas.
async function openPath(path) {
  const folder = await invoke("read_path", { path, lang });
  if (folder === null) {
    showMessage(t("message.no_save_here"));
    return;
  }
  if (folder.file && folder.slots[0].status === "error") {
    showMessage(t("message.not_a_save", folder.name));
    return;
  }
  foldersNav.hidden = true;
  await showFolder(path);
}

async function chooseFolder() {
  const path = await open({ directory: true });
  if (path !== null) await openPath(path);
}

async function chooseFile() {
  const path = await open({
    filters: [{ name: t("file.filter"), extensions: ["dat", "json"] }],
  });
  if (path !== null) await openPath(path);
}

// Glisser-déposer d'un fichier ou d'un dossier, seulement sur l'écran des emplacements.
const dropZone = document.getElementById("drop");
window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(({ payload }) => {
  if (selectionView.hidden) return;
  if (payload.type === "enter" || payload.type === "over") {
    dropZone.hidden = false;
    return;
  }
  dropZone.hidden = true;
  if (payload.type === "drop" && payload.paths.length > 0) openPath(payload.paths[0]);
});

async function start() {
  const folders = await invoke("detect_folders", { lang });
  if (folders.length === 0) {
    showMessage(t("message.no_save_found"));
  } else if (folders.length === 1) {
    await showFolder(folders[0].path);
  } else {
    showMessage("");
    showFolders(folders);
  }
}

document.getElementById("choose").addEventListener("click", chooseFolder);
document.getElementById("choose-file").addEventListener("click", chooseFile);
document.getElementById("quit").addEventListener("click", () => invoke("quit"));
document.getElementById("refresh").addEventListener("click", refresh);
listen("save-changed", refresh);
loadLanguage().then(start);
