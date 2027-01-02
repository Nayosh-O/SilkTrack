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

// Filtres et clé de leur texte dans data/ui.json.
const FILTERS = [
  ["all", "filter.all"],
  ["obtained", "filter.obtained"],
  ["missing", "filter.missing_only"],
];
const JOURNAL_FILTERS = [
  ["all", "filter.all"],
  ["discovered", "filter.discovered"],
  ["completed", "filter.completed"],
  ["missing", "filter.not_found"],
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
  if (state === "completed") return t("status.completed");
  if (state === "obtained") return t("status.obtained");
  if (state === "discovered") {
    const { kills, required } = entry.journal;
    return required ? t("status.discovered_count", kills, required) : t("status.discovered");
  }
  return entry.journal ? t("status.not_found") : t("status.missing");
}

function entryItem(entry) {
  const item = element("li", stateOf(entry));
  const head = element("div", "head");
  head.append(
    element("strong", "", entry.name),
    element("span", "status", statusText(entry)),
  );
  item.append(head);

  // Outils (couleur) et boss (fiche) : la ligne sans libellé donne le lieu.
  // Les lignes d'un Reelbug ont toutes un libellé, le leurre, suivi de ses lieux.
  const placed = entry.color || entry.stats;
  if (!entry.journal && placed && !entry.details.some((d) => !d.label)) {
    item.append(element("p", "spots", t("place.unknown")));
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
      ? [t("sheet.zones"), entry.zones.join(", ")]
      : [t("sheet.place"), entry.details.map((d) => d.text).join(", ")],
    [t("sheet.required"), required],
    [t("sheet.kills"), kills],
    [t("sheet.hp"), stats.hp],
    [t("sheet.hp_black"), stats.hp_black],
    [t("sheet.damage"), stats.damage],
    [t("sheet.hits"), stats.hits],
    journal ? [t("sheet.drops"), stats.drops] : [t("sheet.reward"), stats.reward],
  ];
  document.getElementById("sheet-rows").replaceChildren(
    ...rows.flatMap(([label, value]) => [
      element("dt", "", label),
      element("dd", "", value === null || value === "" ? t("unknown") : String(value)),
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
        // Un clic sur les améliorations ramène à la grille des sections.
        upgradeSection.value = "";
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
  // Les quêtes ont leurs propres filtres et leur propre vue.
  const quests = isQuestCategory(categories[current]);
  const upgrades = isUpgradeCategory(categories[current]);
  const reelbugs = isReelbugCategory(categories[current]);
  const fleas = isFleaCategory(categories[current]);
  const split = quests || upgrades || reelbugs || fleas;
  dashboardView.classList.toggle("wide", split);
  questControls.hidden = !quests;
  upgradeControls.hidden = !upgrades;
  reelbugControls.hidden = !reelbugs;
  fleaControls.hidden = !fleas;
  filtersBar.hidden = split;
  if (split) {
    selects.hidden = true;
    if (quests) renderQuestControls(entries);
    if (upgrades) renderUpgradeControls(entries);
    if (fleas) renderFleaControls(entries);
    return;
  }
  const journal = entries.some((e) => e.journal);
  filtersBar.replaceChildren(
    ...(journal ? JOURNAL_FILTERS : FILTERS).map(([value, key]) => {
      const button = element("button", "", t(key));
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
  fillSelect(zoneSelect, zones, t("zone.all"));
  // Les couleurs gardent l'ordre de la liste : rouge, bleu, jaune.
  const colors = [...new Set(entries.map((e) => e.color).filter(Boolean))];
  fillSelect(colorSelect, colors, t("color.all"));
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
  return t("count.discovered_completed", share(obtained), share(completed));
}

function renderEntries() {
  const count = document.getElementById("category-count");
  const category = categories[current];
  const quests = isQuestCategory(category);
  const upgrades = isUpgradeCategory(category);
  const reelbugs = isReelbugCategory(category);
  const fleas = isFleaCategory(category);
  entryList.hidden = quests || upgrades || reelbugs || fleas;
  questView.hidden = !quests;
  reelbugView.hidden = !reelbugs;
  fleaView.hidden = !fleas;
  if (!upgrades) upgradeGrid.hidden = upgradeView.hidden = true;
  // La barre de progression des quêtes et des puces donne déjà le total.
  count.hidden = quests || fleas;
  if (!category) {
    count.textContent = "";
    entryList.replaceChildren();
    return;
  }
  count.textContent = countText(category);

  const query = simplify(searchInput.value.trim());
  if (quests) {
    renderQuests(category.entries, query);
    return;
  }
  if (upgrades) {
    renderUpgrades(category.entries, query);
    return;
  }
  if (reelbugs) {
    renderReelbugs(category.entries, query);
    return;
  }
  if (fleas) {
    renderFleas(category.entries, query);
    return;
  }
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
    t("game_completion", Math.floor(slot.profile.completion));
  try {
    categories = await invoke("read_progress", { file: slot.file, lang });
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
