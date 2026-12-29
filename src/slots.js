// Écran de sélection d'un emplacement de sauvegarde.

const { invoke } = window.__TAURI__.core;
const { open } = window.__TAURI__.dialog;

const foldersNav = document.getElementById("folders");
const slotsList = document.getElementById("slots");
const message = document.getElementById("message");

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
    card.setAttribute("aria-pressed", "false");
    card.append(...profileContent(slot.profile, slot.place));
    card.addEventListener("click", () => {
      for (const other of slotsList.querySelectorAll("[aria-pressed]")) {
        other.setAttribute("aria-pressed", String(other === card));
      }
    });
  }

  const item = element("li");
  item.append(card);
  return item;
}

function showSlots(folder) {
  showMessage("");
  slotsList.replaceChildren(
    ...folder.slots.map((slot, i) => slotCard(slot, i + 1)),
  );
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
      showSlots(folder);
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

  const folder = await invoke("read_folder", { path });
  if (folder === null) {
    showMessage("Aucune sauvegarde dans ce dossier");
    return;
  }
  foldersNav.hidden = true;
  showSlots(folder);
}

async function start() {
  const folders = await invoke("detect_folders");
  if (folders.length === 0) {
    showMessage("Aucune sauvegarde trouvée");
  } else if (folders.length === 1) {
    showSlots(folders[0]);
  } else {
    showFolders(folders);
  }
}

document.getElementById("choose").addEventListener("click", chooseFolder);
start();
