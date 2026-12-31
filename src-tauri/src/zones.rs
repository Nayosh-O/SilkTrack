//! Lieu d'une sauvegarde, d'après `data/zones.json` (intégré à la compilation).

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::i18n::{self, Lang};

/// Clé : `mapZone/extraRestZone` ; valeur : nom d'un lieu de `data/places.json`.
static ZONES: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/zones.json")).expect("data/zones.json invalide")
});

/// Nom du lieu dans la langue demandée, ou « Zone x/y » s'il n'est pas dans le fichier.
pub fn place_name(map_zone: u64, extra_rest_zone: u64, lang: Lang) -> String {
    let key = format!("{map_zone}/{extra_rest_zone}");
    ZONES
        .get(&key)
        .map_or_else(|| format!("Zone {key}"), |name| i18n::place(name, lang))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_a_known_place() {
        assert_eq!(place_name(44, 28, Lang::Fr), "Manoir Brise-Sel");
    }

    #[test]
    fn shows_the_numbers_of_an_unknown_place() {
        assert_eq!(place_name(999, 0, Lang::Fr), "Zone 999/0");
    }

    #[test]
    fn every_zone_is_a_known_place() {
        for name in ZONES.values() {
            assert!(i18n::is_place(name), "{name}");
        }
    }
}
