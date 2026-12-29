//! Noms des lieux, lus dans `data/zones.json` (intégré à la compilation).

use std::collections::HashMap;
use std::sync::LazyLock;

/// Clé : `mapZone/extraRestZone`.
static PLACES: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/zones.json")).expect("data/zones.json invalide")
});

/// Nom du lieu, ou « Zone x/y » s'il n'est pas dans le fichier.
pub fn place_name(map_zone: u64, extra_rest_zone: u64) -> String {
    let key = format!("{map_zone}/{extra_rest_zone}");
    PLACES
        .get(&key)
        .cloned()
        .unwrap_or_else(|| format!("Zone {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_a_known_place() {
        assert_eq!(place_name(44, 28), "Manoir Brise-Sel");
    }

    #[test]
    fn shows_the_numbers_of_an_unknown_place() {
        assert_eq!(place_name(999, 0), "Zone 999/0");
    }
}
