// Tableau de bord de progression d'un emplacement.

const selectionView = document.getElementById("selection");
const dashboardView = document.getElementById("dashboard");
const entryList = document.getElementById("entries");
const categoriesNav = document.getElementById("categories");
const searchInput = document.getElementById("search");
const dashboardMessage = document.getElementById("dashboard-message");
const filterButtons = [...document.querySelectorAll("#filters button")];

let categories = [];
let current = 0;
let filter = "all";

// Ignore les majuscules et les accents pour la recherche.
function simplify(text) {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

function entryItem(entry) {
  const item = element("li", entry.obtained ? "obtained" : "missing");
  const head = element("div", "head");
  head.append(
    element("strong", "", entry.name),
    element("span", "status", entry.obtained ? "Obtenu" : "Manquant"),
  );
  item.append(head);

  for (const { label, text } of entry.details) {
    const line = element("p", "spots");
    if (label) line.append(element("span", "lure", label), " ");
    line.append(text);
    item.append(line);
  }
  return item;
}

function renderCategories() {
  categoriesNav.replaceChildren(
    ...categories.map((category, i) => {
      const button = element("button", "", category.name);
      button.type = "button";
      button.setAttribute("aria-pressed", String(i === current));
      button.addEventListener("click", () => {
        current = i;
        renderCategories();
        renderEntries();
      });
      return button;
    }),
  );
}

function renderEntries() {
  const count = document.getElementById("category-count");
  const category = categories[current];
  if (!category) {
    count.textContent = "";
    entryList.replaceChildren();
    return;
  }
  const obtained = category.entries.filter((e) => e.obtained).length;
  const percent = Math.floor((obtained / category.entries.length) * 100);
  count.textContent =
    `${category.name} ${obtained} / ${category.entries.length} (${percent}%)`;

  const query = simplify(searchInput.value.trim());
  const visible = category.entries.filter((entry) => {
    if (filter === "obtained" && !entry.obtained) return false;
    if (filter === "missing" && entry.obtained) return false;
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
  renderEntries();
}

async function openDashboard(slot) {
  categories = [];
  renderCategories();
  renderEntries();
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
    renderEntries();
  });
}
searchInput.addEventListener("input", renderEntries);
document.getElementById("back").addEventListener("click", closeDashboard);
