// Tableau de bord de progression d'un emplacement.

const selectionView = document.getElementById("selection");
const dashboardView = document.getElementById("dashboard");
const entryList = document.getElementById("entries");
const categoriesNav = document.getElementById("categories");
const searchInput = document.getElementById("search");
const dashboardMessage = document.getElementById("dashboard-message");
const filtersBar = document.getElementById("filters");
const selects = document.getElementById("selects");
const zoneSelect = document.getElementById("zone");
const colorSelect = document.getElementById("color");
const dlcSelect = document.getElementById("dlc");
const sheet = document.getElementById("sheet");

const FILTERS = [["all", "Tout"], ["obtained", "Obtenu"], ["missing", "Manquant uniquement"]];
const JOURNAL_FILTERS = [
  ["all", "Tout"],
  ["discovered", "Découvert"],
  ["completed", "Complété"],
  ["missing", "Pas trouvé"],
];

let categories = [];
let current = 0;
let filter = "all";

// Ignore les majuscules et les accents pour la recherche.
function simplify(text) {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

// "missing", "obtained", ou pour le journal : "discovered" et "completed".
function stateOf(entry) {
  if (!entry.obtained) return "missing";
  if (!entry.journal) return "obtained";
  return entry.journal.completed ? "completed" : "discovered";
}

function statusText(entry) {
  const state = stateOf(entry);
  if (state === "completed") return "Complété";
  if (state === "obtained") return "Obtenu";
  if (state === "discovered") {
    const { kills, required } = entry.journal;
    return required ? `Découvert ${kills} / ${required}` : "Découvert";
  }
  return entry.journal ? "Pas trouvé" : "Manquant";
}

function entryItem(entry) {
  const item = element("li", stateOf(entry));
  const head = element("div", "head");
  head.append(
    element("strong", "", entry.name),
    element("span", "status", statusText(entry)),
  );
  item.append(head);

  // Hors journal, la ligne sans libellé donne le lieu.
  if (!entry.journal && !entry.details.some((d) => !d.label)) {
    item.append(element("p", "spots", "Lieu inconnu"));
  }
  for (const { label, text } of entry.details) {
    const line = element("p", "spots");
    if (label) line.append(element("span", "lure", label), " ");
    line.append(text);
    item.append(line);
  }
  if (entry.stats) {
    item.classList.add("clickable");
    item.tabIndex = 0;
    item.addEventListener("click", () => openSheet(entry));
    item.addEventListener("keydown", (event) => {
      if (event.key === "Enter") openSheet(entry);
    });
  }
  return item;
}

function fillSheet(entry) {
  const { stats, journal } = entry;
  document.getElementById("sheet-name").textContent = entry.name;
  document.getElementById("sheet-status").textContent = statusText(entry);
  // Seuls les ennemis ont une fiche de journal ; un boss a un lieu et une récompense.
  const { required, kills } = journal ?? stats;
  const rows = [
    journal
      ? ["Zones", entry.zones.join(", ")]
      : ["Lieu", entry.details.map((d) => d.text).join(", ")],
    ["Victoires requises", required],
    ["Victoires", kills],
    ["PV", stats.hp],
    ["PV en version filée noire", stats.hp_black],
    ["Dégâts par coup", stats.damage],
    ["Coups pour tuer (de la première à la dernière aiguille)", stats.hits],
    journal ? ["Butin", stats.drops] : ["Récompense", stats.reward],
  ];
  document.getElementById("sheet-rows").replaceChildren(
    ...rows.flatMap(([label, value]) => [
      element("dt", "", label),
      element("dd", "", value === null || value === "" ? "Inconnu" : String(value)),
    ]),
  );
}

function openSheet(entry) {
  fillSheet(entry);
  sheet.showModal();
}

function renderCategories() {
  categoriesNav.replaceChildren(
    ...categories.map((category, i) => {
      const button = element("button", "", category.name);
      button.type = "button";
      button.setAttribute("aria-pressed", String(i === current));
      button.addEventListener("click", () => {
        current = i;
        filter = "all";
        renderCategories();
        renderControls();
        renderEntries();
      });
      return button;
    }),
  );
}

// Filtres et listes déroulantes propres à la catégorie affichée.
function renderControls() {
  const entries = categories[current]?.entries ?? [];
  const journal = entries.some((e) => e.journal);
  filtersBar.replaceChildren(
    ...(journal ? JOURNAL_FILTERS : FILTERS).map(([value, label]) => {
      const button = element("button", "", label);
      button.type = "button";
      button.setAttribute("aria-pressed", String(value === filter));
      button.addEventListener("click", () => {
        filter = value;
        renderControls();
        renderEntries();
      });
      return button;
    }),
  );

  const zones = [...new Set(entries.flatMap((e) => e.zones))].sort((a, b) =>
    a.localeCompare(b, "fr"),
  );
  fillSelect(zoneSelect, zones, "Toutes les zones");
  // Les couleurs gardent l'ordre de la liste : rouge, bleu, jaune.
  const colors = [...new Set(entries.map((e) => e.color).filter(Boolean))];
  fillSelect(colorSelect, colors, "Toutes les couleurs");
  dlcSelect.hidden = !entries.some((e) => e.dlc);
  if (dlcSelect.hidden) dlcSelect.value = "";
  selects.hidden = zoneSelect.hidden && colorSelect.hidden && dlcSelect.hidden;
}

// Remplit une liste déroulante, cachée s'il n'y a rien à choisir.
// Le choix est gardé quand la sauvegarde est relue.
function fillSelect(select, values, allLabel) {
  const value = values.includes(select.value) ? select.value : "";
  select.replaceChildren(
    new Option(allLabel, ""),
    ...values.map((name) => new Option(name, name)),
  );
  select.value = value;
  select.hidden = values.length === 0;
}

// Seuls les éléments qui comptent dans les 100 % du jeu entrent dans le total.
function countText(category) {
  const { name } = category;
  const entries = category.entries.filter((e) => e.counted);
  const total = entries.length;
  const share = (n) => `${n} / ${total} (${Math.floor((n / total) * 100)}%)`;
  const obtained = entries.filter((e) => e.obtained).length;
  if (!entries.some((e) => e.journal)) return `${name} ${share(obtained)}`;
  const completed = entries.filter((e) => e.journal.completed).length;
  return `Découverts ${share(obtained)} · Complétés ${share(completed)}`;
}

function renderEntries() {
  const count = document.getElementById("category-count");
  const category = categories[current];
  if (!category) {
    count.textContent = "";
    entryList.replaceChildren();
    return;
  }
  count.textContent = countText(category);

  const query = simplify(searchInput.value.trim());
  const visible = category.entries.filter((entry) => {
    if (filter === "obtained" && !entry.obtained) return false;
    if (filter === "missing" && entry.obtained) return false;
    if (filter === "discovered" && stateOf(entry) !== "discovered") return false;
    if (filter === "completed" && stateOf(entry) !== "completed") return false;
    if (zoneSelect.value && !entry.zones.includes(zoneSelect.value)) return false;
    if (colorSelect.value && entry.color !== colorSelect.value) return false;
    if (dlcSelect.value && entry.dlc !== (dlcSelect.value === "dlc")) return false;
    const text = [entry.name, ...entry.details.flatMap((d) => [d.label, d.text])];
    return simplify(text.join(" ")).includes(query);
  });
  entryList.replaceChildren(...visible.map(entryItem));
}

// Recharge l'emplacement affiché ; sans effet si le tableau de bord est fermé.
async function updateDashboard(slot) {
  if (dashboardView.hidden) return;
  dashboardMessage.hidden = true;
  if (!slot || slot.status !== "ok") {
    closeDashboard();
    return;
  }
  document.getElementById("game-completion").textContent =
    `Complétion du jeu : ${Math.floor(slot.profile.completion)}%`;
  try {
    categories = await invoke("read_progress", { file: slot.file });
  } catch (error) {
    categories = [];
    dashboardMessage.textContent = error;
    dashboardMessage.hidden = false;
  }
  renderCategories();
  renderControls();
  renderEntries();
  // La fiche ouverte suit la sauvegarde.
  if (sheet.open) {
    const name = document.getElementById("sheet-name").textContent;
    const entry = categories[current]?.entries.find((e) => e.name === name);
    if (entry) fillSheet(entry);
    else sheet.close();
  }
}

async function openDashboard(slot) {
  categories = [];
  renderCategories();
  renderControls();
  renderEntries();
  selectionView.hidden = true;
  dashboardView.hidden = false;
  window.scrollTo(0, 0);
  await updateDashboard(slot);
}

function closeDashboard() {
  sheet.close();
  dashboardView.hidden = true;
  selectionView.hidden = false;
}

searchInput.addEventListener("input", renderEntries);
zoneSelect.addEventListener("change", renderEntries);
colorSelect.addEventListener("change", renderEntries);
dlcSelect.addEventListener("change", renderEntries);
document.getElementById("sheet-close").addEventListener("click", () => sheet.close());
document.getElementById("back").addEventListener("click", closeDashboard);
