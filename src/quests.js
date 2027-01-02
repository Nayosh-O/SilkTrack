// Catégorie des quêtes : liste groupée par acte ou par zone, filtres et fiche à droite.

const questControls = document.getElementById("quest-controls");
const questView = document.getElementById("quest-view");
const questList = document.getElementById("quest-list");
const questPanel = document.getElementById("quest-panel");
const questType = document.getElementById("quest-type");
const questArea = document.getElementById("quest-area");
const questAct = document.getElementById("quest-act");
const questHide = document.getElementById("quest-hide");

// Ordre des types dans la liste déroulante.
const QUEST_TYPES = ["main", "side", "wish"];

let questGroup = "act";
// Nom de la quête dont la fiche est ouverte.
let questSelected = null;

function isQuestCategory(category) {
  return Boolean(category?.entries.some((e) => e.quest));
}

// Remplit une liste déroulante de paires [valeur, texte] ; le choix est gardé s'il existe encore.
function fillOptions(select, pairs, allLabel) {
  const value = pairs.some(([v]) => v === select.value) ? select.value : "";
  select.replaceChildren(
    new Option(allLabel, ""),
    ...pairs.map(([v, text]) => new Option(text, v)),
  );
  select.value = value;
}

function renderQuestControls(entries) {
  const kinds = QUEST_TYPES.filter((kind) => entries.some((e) => e.quest.kind === kind));
  fillOptions(questType, kinds.map((kind) => [kind, t(`quest.type.${kind}`)]), t("quest.all_types"));
  const areas = [...new Set(entries.map((e) => e.quest.area))].sort((a, b) => a.localeCompare(b, lang));
  fillOptions(questArea, areas.map((area) => [area, area]), t("zone.all"));
  const acts = [...new Set(entries.map((e) => e.quest.act))].sort();
  fillOptions(questAct, acts.map((act) => [String(act), t("quest.act", act)]), t("quest.all_acts"));
  for (const button of document.querySelectorAll("#quest-group button")) {
    button.setAttribute("aria-pressed", String(button.dataset.group === questGroup));
  }
  const done = entries.filter((e) => e.obtained).length;
  document.getElementById("quest-count").textContent = t("quest.finished", done, entries.length);
  document.getElementById("quest-bar").style.width = `${(done / entries.length) * 100}%`;
}

// Quêtes qui passent les filtres et la recherche ; `hide` retire aussi les terminées.
function filterQuests(entries, query, hide) {
  return entries.filter(({ name, obtained, quest }) => {
    if (hide && obtained) return false;
    if (questType.value && quest.kind !== questType.value) return false;
    if (questArea.value && quest.area !== questArea.value) return false;
    if (questAct.value && String(quest.act) !== questAct.value) return false;
    const text = [name, quest.area, quest.giver, quest.goal, quest.reward].filter(Boolean);
    return simplify(text.join(" ")).includes(query);
  });
}

// Groupes dans l'ordre : actes 1 à 3, ou zones par ordre alphabétique.
function groupQuests(entries) {
  const key = (e) => (questGroup === "act" ? e.quest.act : e.quest.area);
  const keys = [...new Set(entries.map(key))].sort((a, b) =>
    questGroup === "act" ? a - b : a.localeCompare(b, lang),
  );
  return keys.map((k) => ({
    title: questGroup === "act" ? t("quest.act", k) : k,
    entries: entries.filter((e) => key(e) === k),
  }));
}

function questTags(quest) {
  const tags = element("span", "tags", `${quest.kind_name} · ${t("quest.act", quest.act)} · ${quest.area}`);
  if (quest.missable) tags.append(" ", element("span", "warn", t("quest.missable")));
  if (quest.steel) tags.append(" ", element("span", "warn", t("quest.steel")));
  return tags;
}

function questRow(entry) {
  const { quest } = entry;
  const item = element("li", entry.obtained ? "done" : "");
  if (entry.name === questSelected) item.classList.add("on");
  const button = element("button");
  button.type = "button";
  button.setAttribute("aria-current", String(entry.name === questSelected));
  const mark = element("span", "mark", entry.obtained ? "✓" : "");
  mark.setAttribute("aria-label", t(entry.obtained ? "quest.done" : "quest.not_done"));
  const body = element("span", "body");
  body.append(element("strong", "", entry.name), questTags(quest));
  for (const [key, value] of [["quest.row.starts", quest.giver], ["quest.row.reward", quest.reward]]) {
    if (!value) continue;
    const info = element("span", "info");
    info.append(element("span", "key", t(key)), " ", value);
    body.append(info);
  }
  button.append(mark, body);
  button.addEventListener("click", () => {
    questSelected = entry.name;
    renderEntries();
  });
  item.append(button);
  return item;
}

function renderQuestPanel(entry) {
  if (!entry) {
    questPanel.replaceChildren(element("p", "muted", t("quest.pick")));
    return;
  }
  const { quest } = entry;
  const nodes = [
    element("p", "kicker", quest.kind_name),
    element("h2", "", entry.name),
    element("p", entry.obtained ? "state done" : "state", t(entry.obtained ? "quest.done" : "quest.not_done")),
  ];
  if (quest.missable) nodes.push(element("p", "warn", t("quest.missable")));
  if (quest.steel) nodes.push(element("p", "warn", t("quest.steel")));

  const rows = [
    ["quest.giver", quest.giver],
    ["quest.area", quest.area],
    ["quest.act_label", t("quest.act", quest.act)],
    ["quest.goal", quest.goal],
    ["quest.reward", quest.reward],
  ];
  if (quest.note) rows.push(["quest.note", quest.note]);
  const list = element("dl");
  for (const [key, value] of rows) {
    list.append(element("dt", "", t(key)), element("dd", "", value ?? t("unknown")));
  }
  nodes.push(list);

  if (quest.needs.length) {
    nodes.push(element("h3", "", t("quest.needs")));
    const needs = element("ul");
    needs.append(...quest.needs.map((need) => element("li", "", need)));
    nodes.push(needs);
  }
  questPanel.replaceChildren(...nodes);
}

function renderQuests(entries, query) {
  const shown = filterQuests(entries, query, questHide.checked);
  // Les compteurs des groupes ignorent « Masquer les terminées ».
  const counted = filterQuests(entries, query, false);
  const groups = groupQuests(shown);
  // La sélection est choisie avant les lignes, pour que la première soit marquée.
  if (!entries.some((e) => e.name === questSelected)) questSelected = groups[0]?.entries[0].name ?? null;
  questList.replaceChildren(
    ...groups.map((group) => {
      const section = element("section");
      const all = counted.filter((e) => groupQuests([e])[0].title === group.title);
      const done = all.filter((e) => e.obtained).length;
      const head = element("h3");
      head.append(element("span", "", group.title), element("span", "count", `${done}/${all.length}`));
      const list = element("ul");
      list.append(...group.entries.map(questRow));
      section.append(head, list);
      return section;
    }),
  );
  renderQuestPanel(entries.find((e) => e.name === questSelected));
}

for (const button of document.querySelectorAll("#quest-group button")) {
  button.addEventListener("click", () => {
    questGroup = button.dataset.group;
    renderControls();
    renderEntries();
  });
}
for (const node of [questType, questArea, questAct, questHide]) {
  node.addEventListener("change", renderEntries);
}
