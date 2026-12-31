//! Langues de l'application : textes traduits, lieux, interface et avancement des traductions.
//!
//! Dans `data/`, un texte s'écrit `"texte"` (français seul) ou `{"fr": "...", "en": "..."}`.
//! Une langue absente n'est pas traduite ; un texte qui finit par ` *` n'est pas vérifié.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    const ALL: [Lang; 2] = [Lang::Fr, Lang::En];

    fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
        }
    }

    /// Nom de la langue, écrit dans cette langue.
    fn name(self) -> &'static str {
        match self {
            Lang::Fr => "Français",
            Lang::En => "English",
        }
    }
}

/// Texte dans chaque langue disponible.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(from = "TextData")]
pub struct Text {
    fr: Option<String>,
    en: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TextData {
    French(String),
    Translated {
        fr: Option<String>,
        en: Option<String>,
    },
}

impl From<TextData> for Text {
    fn from(data: TextData) -> Self {
        match data {
            TextData::French(fr) => Text {
                fr: Some(fr),
                en: None,
            },
            TextData::Translated { fr, en } => Text { fr, en },
        }
    }
}

impl From<&str> for Text {
    fn from(fr: &str) -> Self {
        Text {
            fr: Some(fr.to_string()),
            en: None,
        }
    }
}

impl Text {
    fn in_lang(&self, lang: Lang) -> Option<&String> {
        match lang {
            Lang::Fr => self.fr.as_ref(),
            Lang::En => self.en.as_ref(),
        }
    }

    /// Texte dans la langue demandée ; sinon dans l'autre langue, marqué d'un astérisque.
    pub fn get(&self, lang: Lang) -> String {
        if let Some(text) = self.in_lang(lang) {
            return text.clone();
        }
        match Lang::ALL.iter().find_map(|&other| self.in_lang(other)) {
            Some(text) if text.ends_with(" *") => text.clone(),
            Some(text) => format!("{text} *"),
            None => String::new(),
        }
    }

    /// Présent et vérifié (sans astérisque) dans cette langue.
    fn verified(&self, lang: Lang) -> bool {
        self.in_lang(lang).is_some_and(|text| !text.ends_with(" *"))
    }

    /// Un texte sans lettre (« 250 », « 30 / 17 / 12 ») est le même dans toutes les langues.
    fn neutral(&self) -> bool {
        Lang::ALL
            .iter()
            .filter_map(|&lang| self.in_lang(lang))
            .all(|text| !text.chars().any(char::is_alphabetic))
    }

    /// Le texte est écrit ainsi dans une des langues.
    fn is(&self, written: &str) -> bool {
        Lang::ALL
            .iter()
            .any(|&lang| self.in_lang(lang).is_some_and(|text| text == written))
    }
}

/// Noms des lieux ; les autres fichiers y renvoient par l'un de ces noms.
static PLACES: LazyLock<Vec<Text>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/places.json")).expect("data/places.json invalide")
});

/// Textes de l'interface, par clé.
static UI: LazyLock<HashMap<String, Text>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/ui.json")).expect("data/ui.json invalide")
});

/// Nom d'un lieu de `data/places.json` dans la langue demandée.
pub fn place(name: &str, lang: Lang) -> String {
    match PLACES.iter().find(|place| place.is(name)) {
        Some(place) => place.get(lang),
        None => Text::from(name).get(lang),
    }
}

/// Le nom est dans `data/places.json`.
#[cfg(test)]
pub fn is_place(name: &str) -> bool {
    PLACES.iter().any(|place| place.is(name))
}

/// Un texte de l'interface ; la clé elle-même si elle n'existe pas.
pub fn ui(key: &str, lang: Lang) -> String {
    UI.get(key)
        .map_or_else(|| key.to_string(), |text| text.get(lang))
}

/// Tous les textes de l'interface dans une langue.
pub fn ui_texts(lang: Lang) -> HashMap<String, String> {
    UI.iter()
        .map(|(key, text)| (key.clone(), text.get(lang)))
        .collect()
}

#[derive(Serialize)]
pub struct Language {
    code: &'static str,
    name: &'static str,
    /// Part des textes traduits et vérifiés, arrondie vers le bas.
    percent: u32,
}

/// Chaque langue et l'avancement de sa traduction, d'après les textes donnés,
/// les lieux et l'interface. Un texte présent plusieurs fois ne compte qu'une fois.
pub fn languages<'a>(data: impl IntoIterator<Item = &'a Text>) -> Vec<Language> {
    let texts: HashSet<&Text> = data
        .into_iter()
        .chain(PLACES.iter())
        .chain(UI.values())
        .filter(|text| !text.neutral())
        .collect();
    Lang::ALL
        .iter()
        .map(|&lang| Language {
            code: lang.code(),
            name: lang.name(),
            percent: percent(&texts, lang),
        })
        .collect()
}

fn percent(texts: &HashSet<&Text>, lang: Lang) -> u32 {
    if texts.is_empty() {
        return 100;
    }
    let verified = texts.iter().filter(|text| text.verified(lang)).count();
    // Le résultat ne dépasse pas 100.
    u32::try_from(verified * 100 / texts.len()).unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(json: &str) -> Text {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn reads_a_plain_string_as_french() {
        assert_eq!(text(r#""Boussole""#).get(Lang::Fr), "Boussole");
    }

    #[test]
    fn falls_back_on_the_other_language_with_an_asterisk() {
        let compass = text(r#"{"en": "Compass"}"#);
        assert_eq!(compass.get(Lang::Fr), "Compass *");
        assert_eq!(text(r#""Deep Pearl *""#).get(Lang::En), "Deep Pearl *");
    }

    #[test]
    fn counts_only_verified_texts() {
        let both = text(r#"{"fr": "Boussole", "en": "Compass"}"#);
        let unverified = text(r#"{"fr": "Saltpillo *", "en": "Saltpillo"}"#);
        let number = text(r#""250""#);
        let texts: HashSet<&Text> = [&both, &unverified]
            .into_iter()
            .filter(|t| !t.neutral())
            .collect();
        assert!(number.neutral());
        assert_eq!(percent(&texts, Lang::Fr), 50);
        assert_eq!(percent(&texts, Lang::En), 100);
    }

    #[test]
    fn finds_a_place_by_any_of_its_names() {
        assert_eq!(place("Hatchery Rock", Lang::Fr), "Hatchery Rock *");
        assert_eq!(place("Gouffre d'Os", Lang::Fr), "Gouffre d'Os");
    }

    #[test]
    fn translates_every_interface_text_in_both_languages() {
        for (key, text) in UI.iter() {
            assert!(
                Lang::ALL.iter().all(|&lang| text.in_lang(lang).is_some()),
                "{key}"
            );
        }
    }
}
