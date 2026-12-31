// Langue de l'interface : liste déroulante, textes et avancement des traductions.

const { invoke } = window.__TAURI__.core;

const languageSelect = document.getElementById("language");

// Langue choisie, gardée d'un lancement à l'autre ; anglais par défaut.
let lang = localStorage.getItem("lang") === "fr" ? "fr" : "en";
let texts = {};

// Texte de l'interface ; {0}, {1}… sont remplacés par les valeurs données.
function t(key, ...values) {
  const text = texts[key] ?? key;
  return text.replace(/\{(\d)\}/g, (_, i) => values[i]);
}

// Charge les textes de la langue et traduit les éléments marqués dans index.html.
async function loadLanguage() {
  texts = await invoke("ui_texts", { lang });
  document.documentElement.lang = lang;
  for (const node of document.querySelectorAll("[data-i18n]")) {
    node.textContent = t(node.dataset.i18n);
  }
  for (const node of document.querySelectorAll("[data-i18n-label]")) {
    node.setAttribute("aria-label", t(node.dataset.i18nLabel));
  }
  for (const node of document.querySelectorAll("[data-i18n-placeholder]")) {
    node.placeholder = t(node.dataset.i18nPlaceholder);
  }

  // Une langue traduite à 100 % n'affiche pas son pourcentage.
  const languages = await invoke("languages");
  languageSelect.replaceChildren(
    ...languages.map(({ code, name, percent }) =>
      new Option(percent === 100 ? name : t("language.percent", name, percent), code),
    ),
  );
  languageSelect.value = lang;
}

languageSelect.addEventListener("change", async () => {
  lang = languageSelect.value;
  localStorage.setItem("lang", lang);
  await loadLanguage();
  // Relit l'écran affiché, dont les noms viennent du backend.
  await refresh();
});
