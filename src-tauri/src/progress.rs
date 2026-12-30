//! Catégories du tableau de bord, décrites dans `data/` (intégré à la compilation).

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::save::parse;

#[derive(Serialize)]
pub struct Category {
    pub name: &'static str,
    pub entries: Vec<Entry>,
}

/// Un élément et son statut dans une partie.
#[derive(Serialize)]
pub struct Entry {
    pub name: String,
    pub obtained: bool,
    pub details: Vec<Detail>,
}

/// Ligne d'information d'un élément ; `label` peut être vide.
#[derive(Serialize)]
pub struct Detail {
    pub label: String,
    pub text: String,
}

#[derive(Deserialize)]
struct Reelbug {
    /// Nom interne, tel qu'il est écrit dans la sauvegarde.
    id: String,
    name: String,
    spots: Vec<Spot>,
}

/// Un lieu de pêche et le leurre qu'il demande.
#[derive(Deserialize)]
struct Spot {
    place: String,
    lure: String,
}

#[derive(Deserialize)]
struct Boss {
    name: String,
    place: Option<String>,
    /// Le boss est vaincu dès qu'une des règles est vraie.
    rules: Vec<Rule>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Rule {
    /// Booléen de `playerData`.
    Flag(String),
    /// Ennemi tué au moins une fois d'après le journal de chasse.
    Kill(String),
}

static REELBUGS: LazyLock<Vec<Reelbug>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/reelbugs.json"))
        .expect("data/reelbugs.json invalide")
});

static BOSSES: LazyLock<Vec<Boss>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/bosses.json")).expect("data/bosses.json invalide")
});

/// Toutes les catégories, avec le statut de chaque élément dans la sauvegarde.
pub fn categories(save: &Value) -> Vec<Category> {
    vec![
        Category {
            name: "Reelbugs",
            entries: reelbugs(save),
        },
        Category {
            name: "Boss",
            entries: bosses(save),
        },
    ]
}

fn reelbugs(save: &Value) -> Vec<Entry> {
    let caught = parse::caught_names(save);
    REELBUGS
        .iter()
        .map(|reelbug| Entry {
            name: reelbug.name.clone(),
            obtained: caught.contains(reelbug.id.as_str()),
            details: by_lure(&reelbug.spots),
        })
        .collect()
}

/// Regroupe les lieux par leurre, dans l'ordre où les leurres apparaissent.
fn by_lure(spots: &[Spot]) -> Vec<Detail> {
    let mut details: Vec<Detail> = Vec::new();
    for spot in spots {
        match details.iter_mut().find(|d| d.label == spot.lure) {
            Some(detail) => {
                detail.text.push_str(", ");
                detail.text.push_str(&spot.place);
            }
            None => details.push(Detail {
                label: spot.lure.clone(),
                text: spot.place.clone(),
            }),
        }
    }
    details
}

fn bosses(save: &Value) -> Vec<Entry> {
    BOSSES
        .iter()
        .map(|boss| Entry {
            name: boss.name.clone(),
            obtained: boss.rules.iter().any(|rule| match rule {
                Rule::Flag(key) => parse::flag(save, key),
                Rule::Kill(name) => parse::kills(save, name) > 0,
            }),
            details: boss
                .place
                .iter()
                .map(|place| Detail {
                    label: String::new(),
                    text: place.clone(),
                })
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obtained(entries: &[Entry]) -> Vec<&str> {
        entries
            .iter()
            .filter(|e| e.obtained)
            .map(|e| e.name.as_str())
            .collect()
    }

    #[test]
    fn marks_only_what_the_save_contains() {
        let save = json!({ "playerData": {
            "defeatedCoralDrillers": true,
            "defeatedBellBeast": false,
            "Collectables": { "savedData": [{ "Name": "Reelbug Spindle" }] },
            "EnemyJournalKillData": { "list": [
                { "Name": "Mossbone Mother", "Record": { "Kills": 4 } },
                { "Name": "Lost Lace", "Record": { "Kills": 1 } },
                { "Name": "Shakra", "Record": { "Kills": 0 } }
            ]}
        }});
        let list = categories(&save);
        assert_eq!(list[0].entries.len(), 60);
        assert_eq!(obtained(&list[0].entries), ["Spindélin"]);
        assert_eq!(list[1].entries.len(), 49);
        assert_eq!(
            obtained(&list[1].entries),
            ["Mère Forestière", "Grandes Volucornes", "Lace Déchue"]
        );
    }
}
