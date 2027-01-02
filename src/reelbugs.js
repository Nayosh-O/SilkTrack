// Catégorie des Reelbugs : liste à gauche, fiche à droite.

const reelbugControls = document.getElementById("reelbug-controls");
const reelbugView = document.getElementById("reelbug-view");
const reelbugList = document.getElementById("reelbug-list");
const reelbugPanel = document.getElementById("reelbug-panel");
const reelbugHide = document.getElementById("reelbug-hide");

// Nom du Reelbug dont la fiche est ouverte.
let reelbugSelected = null;

function isReelbugCategory(category) {
  return Boolean(category?.entries.some((e) => e.reelbug));
}

// Texte cherché : nom, leurres, lieux et bassins.
function reelbugText({ name, reelbug }) {
  const words = [name, reelbug.tip ?? ""];
  for (const group of reelbug.lures) {
    words.push(group.lure, ...group.spots.flatMap((s) => [s.place, s.pool ?? ""]));
  }
  return simplify(words.join(" "));
}

// « 35,3 % » en français, « 35.3% » en anglais.
function formatChance(chance) {
  const number = chance.toLocaleString(lang === "fr" ? "fr-FR" : "en-US");
  return lang === "fr" ? `${number} %` : `${number}%`;
}

function reelbugRow(entry) {
  const item = element("li", entry.obtained ? "done" : "");
  if (entry.name === reelbugSelected) item.classList.add("on");
  const button = element("button");
  button.type = "button";
  button.setAttribute("aria-current", String(entry.name === reelbugSelected));
  const mark = element("span", "mark", entry.obtained ? "✓" : "");
  mark.setAttribute("aria-label", t(entry.obtained ? "status.obtained" : "status.missing"));
  const body = element("span", "body");
  const { difficulty, tier } = entry.reelbug;
  body.append(element("strong", "", entry.name), element("span", "tags", `${difficulty} · ${tier}`));
  button.append(mark, body);
  button.addEventListener("click", () => {
    reelbugSelected = entry.name;
    renderEntries();
  });
  item.append(button);
  return item;
}

function renderReelbugPanel(entry) {
  if (!entry) {
    reelbugPanel.replaceChildren(element("p", "muted", t("quest.pick")));
    return;
  }
  const { reelbug } = entry;
  const nodes = [
    element("p", "kicker", t("reelbug.kicker")),
    element("h2", "", entry.name),
    element("p", entry.obtained ? "state done" : "state", t(entry.obtained ? "status.obtained" : "status.missing")),
  ];
  const facts = element("dl");
  for (const [key, value] of [
    ["reelbug.size", reelbug.size],
    ["reelbug.difficulty", reelbug.difficulty],
    ["reelbug.tier", reelbug.tier],
  ]) {
    facts.append(element("dt", "", t(key)), element("dd", "", value));
  }
  nodes.push(facts);
  if (reelbug.tip) {
    nodes.push(element("h3", "", t("reelbug.tip")), element("p", "tip", reelbug.tip));
  }
  nodes.push(element("h3", "", t("reelbug.chances")));
  for (const group of reelbug.lures) {
    nodes.push(element("h4", "", group.lure));
    const spots = element("ul", "chances");
    for (const spot of group.spots) {
      const line = element("li");
      const where = spot.pool ? `${spot.place}, ${spot.pool}` : spot.place;
      line.append(element("span", "", where), element("span", "chance", formatChance(spot.chance)));
      spots.append(line);
    }
    nodes.push(spots);
  }
  reelbugPanel.replaceChildren(...nodes);
}

function renderReelbugs(entries, query) {
  const shown = entries.filter(
    (entry) => !(reelbugHide.checked && entry.obtained) && reelbugText(entry).includes(query),
  );
  document.getElementById("reelbug-shown").textContent = t("reelbug.shown", shown.length);
  // La sélection est choisie avant les lignes, pour que la première soit marquée.
  if (!shown.some((e) => e.name === reelbugSelected)) reelbugSelected = shown[0]?.name ?? null;
  const list = element("ul");
  list.append(...shown.map(reelbugRow));
  reelbugList.replaceChildren(list);
  renderReelbugPanel(entries.find((e) => e.name === reelbugSelected));
}

reelbugHide.addEventListener("change", renderEntries);
