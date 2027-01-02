// Catégorie des puces perdues : liste groupée par acte ou par zone, filtres et fiche à droite.

const fleaControls = document.getElementById("flea-controls");
const fleaView = document.getElementById("flea-view");
const fleaList = document.getElementById("flea-list");
const fleaPanel = document.getElementById("flea-panel");
const fleaArea = document.getElementById("flea-area");
const fleaAct = document.getElementById("flea-act");
const fleaHide = document.getElementById("flea-hide");

let fleaGroup = "act";
// Nom de la puce dont la fiche est ouverte.
let fleaSelected = null;

function isFleaCategory(category) {
  return Boolean(category?.entries.some((e) => e.flea));
}

function renderFleaControls(entries) {
  const areas = [...new Set(entries.map((e) => e.flea.area))].sort((a, b) => a.localeCompare(b, lang));
  fillOptions(fleaArea, areas.map((area) => [area, area]), t("zone.all"));
  const acts = [...new Set(entries.map((e) => e.flea.act))].sort();
  fillOptions(fleaAct, acts.map((act) => [String(act), t("quest.act", act)]), t("quest.all_acts"));
  for (const button of document.querySelectorAll("#flea-group button")) {
    button.setAttribute("aria-pressed", String(button.dataset.group === fleaGroup));
  }
  const found = entries.filter((e) => e.obtained).length;
  document.getElementById("flea-count").textContent = t("flea.found_count", found, entries.length);
  document.getElementById("flea-bar").style.width = `${(found / entries.length) * 100}%`;
}

// Puces qui passent les filtres et la recherche ; `hide` retire aussi les trouvées.
function filterFleas(entries, query, hide) {
  return entries.filter(({ name, obtained, flea }) => {
    if (hide && obtained) return false;
    if (fleaArea.value && flea.area !== fleaArea.value) return false;
    if (fleaAct.value && String(flea.act) !== fleaAct.value) return false;
    const text = [name, flea.area, flea.how, ...flea.needs].filter(Boolean);
    return simplify(text.join(" ")).includes(query);
  });
}

// Groupes dans l'ordre : actes croissants, ou zones par ordre alphabétique.
function fleaGroupTitle(entry) {
  return fleaGroup === "act" ? t("quest.act", entry.flea.act) : entry.flea.area;
}

function groupFleas(entries) {
  const sorted = [...entries].sort((a, b) =>
    fleaGroup === "act" ? a.flea.act - b.flea.act : a.flea.area.localeCompare(b.flea.area, lang),
  );
  const titles = [...new Set(sorted.map(fleaGroupTitle))];
  return titles.map((title) => ({ title, entries: sorted.filter((e) => fleaGroupTitle(e) === title) }));
}

function fleaRow(entry) {
  const { flea } = entry;
  const item = element("li", entry.obtained ? "done" : "");
  if (entry.name === fleaSelected) item.classList.add("on");
  const button = element("button");
  button.type = "button";
  button.setAttribute("aria-current", String(entry.name === fleaSelected));
  const mark = element("span", "mark", entry.obtained ? "✓" : "");
  mark.setAttribute("aria-label", t(entry.obtained ? "flea.found" : "flea.not_found"));
  const body = element("span", "body");
  body.append(element("strong", "", entry.name), element("span", "tags", `${t("quest.act", flea.act)} · ${flea.area}`));
  button.append(mark, body);
  button.addEventListener("click", () => {
    fleaSelected = entry.name;
    renderEntries();
  });
  item.append(button);
  return item;
}

function renderFleaPanel(entry) {
  if (!entry) {
    fleaPanel.replaceChildren(element("p", "muted", t("flea.pick")));
    return;
  }
  const { flea } = entry;
  const nodes = [
    element("p", "kicker", t("category.fleas")),
    element("h2", "", entry.name),
    element("p", entry.obtained ? "state done" : "state", t(entry.obtained ? "flea.found" : "flea.not_found")),
  ];
  const rows = [
    ["quest.area", flea.area],
    ["quest.act_label", t("quest.act", flea.act)],
    ["upgrade.how", flea.how],
  ];
  const list = element("dl");
  for (const [key, value] of rows) {
    list.append(element("dt", "", t(key)), element("dd", "", value ?? t("unknown")));
  }
  nodes.push(list);
  if (flea.needs.length) {
    nodes.push(element("h3", "", t("upgrade.needs")));
    const needs = element("ul");
    needs.append(...flea.needs.map((need) => element("li", "", need)));
    nodes.push(needs);
  }
  fleaPanel.replaceChildren(...nodes);
}

function renderFleas(entries, query) {
  const shown = filterFleas(entries, query, fleaHide.checked);
  // Les compteurs des groupes ignorent « Masquer les trouvées ».
  const counted = filterFleas(entries, query, false);
  const groups = groupFleas(shown);
  // La sélection est choisie avant les lignes, pour que la première soit marquée.
  if (!shown.some((e) => e.name === fleaSelected)) fleaSelected = groups[0]?.entries[0].name ?? null;
  fleaList.replaceChildren(
    ...groups.map((group) => {
      const section = element("section");
      const all = counted.filter((e) => fleaGroupTitle(e) === group.title);
      const found = all.filter((e) => e.obtained).length;
      const head = element("h3");
      head.append(element("span", "", group.title), element("span", "count", `${found}/${all.length}`));
      const list = element("ul");
      list.append(...group.entries.map(fleaRow));
      section.append(head, list);
      return section;
    }),
  );
  renderFleaPanel(entries.find((e) => e.name === fleaSelected));
}

for (const button of document.querySelectorAll("#flea-group button")) {
  button.addEventListener("click", () => {
    fleaGroup = button.dataset.group;
    renderControls();
    renderEntries();
  });
}
for (const node of [fleaArea, fleaAct, fleaHide]) {
  node.addEventListener("change", renderEntries);
}
