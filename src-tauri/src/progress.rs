//! Catégories du tableau de bord, décrites dans `data/` (intégré à la compilation).

use std::collections::HashMap;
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
    /// Fiche du journal de chasse, pour les ennemis.
    pub journal: Option<Journal>,
    pub zones: Vec<String>,
    pub dlc: bool,
    /// Chiffres de la fiche, pour les ennemis et les boss.
    pub stats: Option<Stats>,
}

/// Contenu de la fiche d'un ennemi ou d'un boss ; un champ absent n'est pas connu.
#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Stats {
    pub hp: Option<String>,
    /// Points de vie de la version filée noire.
    pub hp_black: Option<String>,
    pub damage: Option<String>,
    /// Coups pour tuer, de la première aiguille à la dernière.
    pub hits: Option<String>,
    pub drops: Option<String>,
    /// Récompense, pour les boss.
    pub reward: Option<String>,
    /// Victoires qui complètent la fiche du journal, pour les boss.
    pub required: Option<u64>,
    /// Victoires lues dans la sauvegarde, pour les boss.
    pub kills: Option<u64>,
}

#[derive(Serialize)]
pub struct Journal {
    pub kills: u64,
    /// Victoires qui complètent la fiche ; absent si le nombre n'est pas connu.
    pub required: Option<u64>,
    pub completed: bool,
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
struct Enemy {
    /// Nom interne dans le journal de chasse.
    id: String,
    name: String,
    kills: Option<u64>,
    zones: Vec<String>,
    #[serde(default)]
    dlc: bool,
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

static ENEMIES: LazyLock<Vec<Enemy>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/enemies.json"))
        .expect("data/enemies.json invalide")
});

/// Chiffres des fiches, par nom interne.
static ENEMY_STATS: LazyLock<HashMap<String, Stats>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/enemy_stats.json"))
        .expect("data/enemy_stats.json invalide")
});

/// Chiffres des fiches des boss, par nom affiché.
static BOSS_STATS: LazyLock<HashMap<String, Stats>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/boss_stats.json"))
        .expect("data/boss_stats.json invalide")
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
        Category {
            name: "Ennemis",
            entries: enemies(save),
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
            journal: None,
            zones: Vec::new(),
            dlc: false,
            stats: None,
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
            journal: None,
            zones: Vec::new(),
            dlc: false,
            stats: Some(boss_stats(save, boss)),
        })
        .collect()
}

fn boss_stats(save: &Value, boss: &Boss) -> Stats {
    let mut stats = BOSS_STATS.get(&boss.name).cloned().unwrap_or_default();
    // Un boss détecté par un drapeau n'a pas de compteur à lui.
    stats.kills = boss.rules.iter().find_map(|rule| match rule {
        Rule::Kill(name) => Some(parse::kills(save, name)),
        Rule::Flag(_) => None,
    });
    stats
}

/// Un ennemi est obtenu (découvert) dès sa première victoire.
fn enemies(save: &Value) -> Vec<Entry> {
    ENEMIES
        .iter()
        .map(|enemy| {
            let kills = parse::kills(save, &enemy.id);
            Entry {
                name: enemy.name.clone(),
                obtained: kills > 0,
                details: vec![Detail {
                    label: String::new(),
                    text: enemy.zones.join(", "),
                }],
                journal: Some(Journal {
                    kills,
                    required: enemy.kills,
                    completed: enemy.kills.is_some_and(|required| kills >= required),
                }),
                zones: enemy.zones.clone(),
                dlc: enemy.dlc,
                stats: Some(ENEMY_STATS.get(&enemy.id).cloned().unwrap_or_default()),
            }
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

    #[test]
    fn every_sheet_belongs_to_an_enemy() {
        for id in ENEMY_STATS.keys() {
            assert!(ENEMIES.iter().any(|e| &e.id == id), "{id}");
        }
    }

    #[test]
    fn every_boss_has_a_sheet() {
        assert_eq!(BOSS_STATS.len(), BOSSES.len());
        for boss in BOSSES.iter() {
            assert!(BOSS_STATS.contains_key(&boss.name), "{}", boss.name);
        }
    }

    #[test]
    fn completes_an_enemy_at_the_required_kills() {
        let save = json!({ "playerData": { "EnemyJournalKillData": { "list": [
            { "Name": "MossBone Crawler", "Record": { "Kills": 25 } },
            { "Name": "MossBone Fly", "Record": { "Kills": 19 } }
        ]}}});
        let list = enemies(&save);
        assert_eq!(list.len(), 217);
        assert_eq!(obtained(&list), ["Ver Verdoyant", "Moucheton Verdoyant"]);
        let completed: Vec<&str> = list
            .iter()
            .filter(|e| e.journal.as_ref().is_some_and(|j| j.completed))
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(completed, ["Ver Verdoyant"]);
    }
}
