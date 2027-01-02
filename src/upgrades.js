// Catégorie des améliorations : grille des sections, puis liste et fiche à droite.

const upgradeControls = document.getElementById("upgrade-controls");
const upgradeGrid = document.getElementById("upgrade-grid");
const upgradeView = document.getElementById("upgrade-view");
const upgradeList = document.getElementById("upgrade-list");
const upgradePanel = document.getElementById("upgrade-panel");
const upgradeSection = document.getElementById("upgrade-section");
const upgradeHide = document.getElementById("upgrade-hide");

// Nom de l'amélioration dont la fiche est ouverte.
let upgradeSelected = null;

function isUpgradeCategory(category) {
  return Boolean(category?.entries.some((e) => e.upgrade));
}

// Sections dans l'ordre de data/upgrades.json, avec leurs éléments.
function upgradeSections(entries) {
  const keys = [...new Set(entries.map((e) => e.upgrade.section))];
  return keys.map((key) => {
    const items = entries.filter((e) => e.upgrade.section === key);
    return { key, name: items[0].upgrade.section_name, entries: items };
  });
}

function renderUpgradeControls(entries) {
  const sections = upgradeSections(entries);
  fillOptions(upgradeSection, sections.map((s) => [s.key, s.name]), t("upgrade.all_sections"));
}

// Améliorations qui passent la section et la recherche ; `hide` retire aussi les trouvées.
function filterUpgrades(entries, query, hide) {
  return entries.filter(({ name, obtained, upgrade }) => {
    if (hide && obtained) return false;
    if (upgradeSection.value && upgrade.section !== upgradeSection.value) return false;
    const text = [name, upgrade.section_name, upgrade.area, upgrade.source_name, upgrade.how].filter(Boolean);
    return simplify(text.join(" ")).includes(query);
  });
}

function upgradeCard(section) {
  const found = section.entries.filter((e) => e.obtained).length;
  const total = section.entries.length;
  const item = element("li", found === total ? "done" : "");
  const button = element("button");
  button.type = "button";
  const bar = element("span", "bar");
  const fill = element("i");
  fill.style.width = `${(found / total) * 100}%`;
  bar.append(fill);
  button.append(
    element("strong", "", section.name),
    element("span", "muted", t("upgrade.entries", found, total)),
    bar,
  );
  button.addEventListener("click", () => {
    upgradeSection.value = section.key;
    upgradeSelected = null;
    renderEntries();
  });
  item.append(button);
  return item;
}

function upgradeRow(entry) {
  const { upgrade } = entry;
  const item = element("li", entry.obtained ? "done" : "");
  if (entry.name === upgradeSelected) item.classList.add("on");
  const button = element("button");
  button.type = "button";
  button.setAttribute("aria-current", String(entry.name === upgradeSelected));
  const mark = element("span", "mark", entry.obtained ? "✓" : "");
  mark.setAttribute("aria-label", t(entry.obtained ? "upgrade.found" : "upgrade.not_found"));
  const body = element("span", "body");
  const tags = `${upgrade.source_name} · ${t("quest.act", upgrade.act)} · ${upgrade.area}`;
  body.append(element("strong", "", entry.name), element("span", "tags", tags));
  button.append(mark, body);
  button.addEventListener("click", () => {
    upgradeSelected = entry.name;
    renderEntries();
  });
  item.append(button);
  return item;
}

function renderUpgradePanel(entry) {
  if (!entry) {
    upgradePanel.replaceChildren(element("p", "muted", t("quest.pick")));
    return;
  }
  const { upgrade } = entry;
  const nodes = [
    element("p", "kicker", upgrade.section_name),
    element("h2", "", entry.name),
    element("p", entry.obtained ? "state done" : "state", t(entry.obtained ? "upgrade.found" : "upgrade.not_found")),
  ];
  const rows = [
    ["upgrade.source", upgrade.source_name],
    ["quest.area", upgrade.area],
    ["quest.act_label", t("quest.act", upgrade.act)],
    ["upgrade.how", upgrade.how],
  ];
  const list = element("dl");
  for (const [key, value] of rows) {
    list.append(element("dt", "", t(key)), element("dd", "", value ?? t("unknown")));
  }
  nodes.push(list);
  if (upgrade.needs.length) {
    nodes.push(element("h3", "", t("upgrade.needs")));
    const needs = element("ul");
    needs.append(...upgrade.needs.map((need) => element("li", "", need)));
    nodes.push(needs);
  }
  upgradePanel.replaceChildren(...nodes);
}

function renderUpgrades(entries, query) {
  // Sans section ni recherche : la grille des sections.
  const grid = !upgradeSection.value && !query;
  upgradeGrid.hidden = !grid;
  upgradeView.hidden = grid;
  const shown = filterUpgrades(entries, query, upgradeHide.checked);
  document.getElementById("upgrade-shown").textContent = grid ? "" : t("upgrade.shown", shown.length);
  if (grid) {
    upgradeGrid.replaceChildren(...upgradeSections(entries).map(upgradeCard));
    return;
  }
  // Les compteurs des sections ignorent « Masquer les trouvés ».
  const counted = filterUpgrades(entries, query, false);
  // La sélection est choisie avant les lignes, pour que la première soit marquée.
  if (!shown.some((e) => e.name === upgradeSelected)) upgradeSelected = shown[0]?.name ?? null;
  upgradeList.replaceChildren(
    ...upgradeSections(shown).map((group) => {
      const all = counted.filter((e) => e.upgrade.section === group.key);
      const found = all.filter((e) => e.obtained).length;
      const section = element("section");
      const head = element("h3");
      head.append(element("span", "", group.name), element("span", "count", `${found}/${all.length}`));
      const list = element("ul");
      list.append(...group.entries.map(upgradeRow));
      section.append(head, list);
      return section;
    }),
  );
  renderUpgradePanel(entries.find((e) => e.name === upgradeSelected));
}

upgradeSection.addEventListener("change", () => {
  upgradeSelected = null;
  renderEntries();
});
upgradeHide.addEventListener("change", renderEntries);
