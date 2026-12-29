// Tableau de bord de progression d'un emplacement.

const selectionView = document.getElementById("selection");
const dashboardView = document.getElementById("dashboard");
const reelbugList = document.getElementById("reelbugs");
const searchInput = document.getElementById("search");
const dashboardMessage = document.getElementById("dashboard-message");
const filterButtons = [...document.querySelectorAll("#filters button")];

let reelbugs = [];
let filter = "all";

// Ignore les majuscules et les accents pour la recherche.
function simplify(text) {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

function reelbugItem(reelbug) {
  const item = element("li", reelbug.obtained ? "obtained" : "missing");
  const head = element("div", "head");
  head.append(
    element("strong", "", reelbug.name),
    element("span", "status", reelbug.obtained ? "Obtenu" : "Manquant"),
  );
  item.append(head);

  // Les lieux sont regroupés par leurre.
  for (const lure of new Set(reelbug.spots.map((spot) => spot.lure))) {
    const places = reelbug.spots
      .filter((spot) => spot.lure === lure)
      .map((spot) => spot.place);
    const line = element("p", "spots");
    line.append(element("span", "lure", lure), ` ${places.join(", ")}`);
    item.append(line);
  }
  return item;
}

function renderReelbugs() {
  const obtained = reelbugs.filter((r) => r.obtained).length;
  const percent = reelbugs.length ? Math.floor((obtained / reelbugs.length) * 100) : 0;
  document.getElementById("reelbug-count").textContent =
    `${obtained} / ${reelbugs.length} (${percent}%)`;

  const query = simplify(searchInput.value.trim());
  const visible = reelbugs.filter((r) => {
    if (filter === "obtained" && !r.obtained) return false;
    if (filter === "missing" && r.obtained) return false;
    const text = [r.name, ...r.spots.flatMap((s) => [s.place, s.lure])].join(" ");
    return simplify(text).includes(query);
  });
  reelbugList.replaceChildren(...visible.map(reelbugItem));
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
    reelbugs = await invoke("read_reelbugs", { file: slot.file });
  } catch (error) {
    reelbugs = [];
    dashboardMessage.textContent = error;
    dashboardMessage.hidden = false;
  }
  renderReelbugs();
}

async function openDashboard(slot) {
  reelbugs = [];
  renderReelbugs();
  selectionView.hidden = true;
  dashboardView.hidden = false;
  window.scrollTo(0, 0);
  await updateDashboard(slot);
}

function closeDashboard() {
  dashboardView.hidden = true;
  selectionView.hidden = false;
}

for (const button of filterButtons) {
  button.addEventListener("click", () => {
    filter = button.dataset.filter;
    for (const other of filterButtons) {
      other.setAttribute("aria-pressed", String(other === button));
    }
    renderReelbugs();
  });
}
searchInput.addEventListener("input", renderReelbugs);
document.getElementById("back").addEventListener("click", closeDashboard);
