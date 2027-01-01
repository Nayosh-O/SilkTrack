//! Catégories du tableau de bord, décrites dans `data/` (intégré à la compilation).

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::i18n::{self, Lang, Text};
use crate::save::parse;

#[derive(Serialize)]
pub struct Category {
    pub name: String,
    pub entries: Vec<Entry>,
}

/// Un élément et son statut dans une partie, avec ses textes dans la langue choisie.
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
    /// Couleur de l'outil : rouge, bleu ou jaune.
    pub color: Option<String>,
    /// Faux pour un élément qui ne compte pas dans les 100 % du jeu.
    pub counted: bool,
}

/// Contenu de la fiche d'un ennemi ou d'un boss ; un champ absent n'est pas connu.
#[derive(Default, Serialize)]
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

/// Fiche telle qu'elle est écrite dans `data/`.
#[derive(Default, Deserialize)]
struct Sheet {
    hp: Option<Text>,
    hp_black: Option<Text>,
    damage: Option<Text>,
    hits: Option<Text>,
    drops: Option<Text>,
    reward: Option<Text>,
    required: Option<u64>,
}

impl Sheet {
    fn stats(&self, lang: Lang) -> Stats {
        let text = |field: &Option<Text>| field.as_ref().map(|t| t.get(lang));
        Stats {
            hp: text(&self.hp),
            hp_black: text(&self.hp_black),
            damage: text(&self.damage),
            hits: text(&self.hits),
            drops: text(&self.drops),
            reward: text(&self.reward),
            required: self.required,
            kills: None,
        }
    }

    fn texts(&self) -> impl Iterator<Item = &Text> {
        [
            &self.hp,
            &self.hp_black,
            &self.damage,
            &self.hits,
            &self.drops,
            &self.reward,
        ]
        .into_iter()
        .flatten()
    }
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
    name: Text,
    spots: Vec<Spot>,
}

/// Un lieu de pêche et le leurre qu'il demande.
#[derive(Deserialize)]
struct Spot {
    /// Nom d'un lieu de `data/places.json`.
    place: String,
    lure: Text,
}

#[derive(Deserialize)]
struct Boss {
    name: Text,
    place: Option<Text>,
    /// Le boss est vaincu dès qu'une des règles est vraie.
    rules: Vec<Rule>,
}

#[derive(Deserialize)]
struct Enemy {
    /// Nom interne dans le journal de chasse.
    id: String,
    name: Text,
    kills: Option<u64>,
    /// Noms de lieux de `data/places.json`.
    zones: Vec<String>,
    #[serde(default)]
    dlc: bool,
}

#[derive(Deserialize)]
struct Tool {
    /// Noms internes dans `Tools` ; l'outil est obtenu dès que l'un d'eux est débloqué.
    ids: Vec<String>,
    color: Text,
    name: Text,
    place: Option<Text>,
    upgrade: Option<Upgrade>,
    #[serde(default)]
    dlc: bool,
    #[serde(default = "yes")]
    counted: bool,
    /// Remarque affichée avec l'outil.
    note: Option<Text>,
}

/// Version améliorée d'un outil, qui en change le nom.
#[derive(Deserialize)]
struct Upgrade {
    id: String,
    name: Text,
    place: Option<Text>,
}

fn yes() -> bool {
    true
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

static TOOLS: LazyLock<Vec<Tool>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/tools.json")).expect("data/tools.json invalide")
});

/// Chiffres des fiches, par nom interne.
static ENEMY_STATS: LazyLock<HashMap<String, Sheet>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/enemy_stats.json"))
        .expect("data/enemy_stats.json invalide")
});

/// Chiffres des fiches des boss, par nom français du boss.
static BOSS_STATS: LazyLock<HashMap<String, Sheet>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/boss_stats.json"))
        .expect("data/boss_stats.json invalide")
});

/// Toutes les catégories, avec le statut de chaque élément dans la sauvegarde.
pub fn categories(save: &Value, lang: Lang) -> Vec<Category> {
    let category = |key: &str, entries| Category {
        name: i18n::ui(key, lang),
        entries,
    };
    vec![
        category("category.reelbugs", reelbugs(save, lang)),
        category("category.bosses", bosses(save, lang)),
        category("category.enemies", enemies(save, lang)),
        category("category.tools", tools(save, lang)),
    ]
}

/// Tous les textes traduisibles des catégories (hors lieux de `data/places.json`).
pub fn texts() -> impl Iterator<Item = &'static Text> {
    let reelbugs = REELBUGS
        .iter()
        .flat_map(|r| std::iter::once(&r.name).chain(r.spots.iter().map(|s| &s.lure)));
    let bosses = BOSSES
        .iter()
        .flat_map(|b| std::iter::once(&b.name).chain(&b.place));
    let enemies = ENEMIES.iter().map(|e| &e.name);
    let sheets = ENEMY_STATS
        .values()
        .chain(BOSS_STATS.values())
        .flat_map(Sheet::texts);
    let tools = TOOLS.iter().flat_map(|t| {
        let upgrade = t
            .upgrade
            .iter()
            .flat_map(|u| std::iter::once(&u.name).chain(&u.place));
        [&t.name, &t.color]
            .into_iter()
            .chain(&t.place)
            .chain(&t.note)
            .chain(upgrade)
    });
    reelbugs
        .chain(bosses)
        .chain(enemies)
        .chain(sheets)
        .chain(tools)
}

/// Un outil amélioré prend le nom de son amélioration.
fn tools(save: &Value, lang: Lang) -> Vec<Entry> {
    let unlocked = parse::unlocked_tools(save);
    TOOLS
        .iter()
        .map(|tool| {
            let upgraded = tool
                .upgrade
                .as_ref()
                .filter(|upgrade| unlocked.contains(upgrade.id.as_str()));
            let mut details: Vec<Detail> = tool
                .place
                .iter()
                .map(|place| Detail {
                    label: String::new(),
                    text: place.get(lang),
                })
                .collect();
            if let Some(upgrade) = &tool.upgrade {
                details.push(Detail {
                    label: i18n::ui("detail.upgrade", lang),
                    text: match &upgrade.place {
                        Some(place) => format!("{} : {}", upgrade.name.get(lang), place.get(lang)),
                        None => upgrade.name.get(lang),
                    },
                });
            }
            details.extend(tool.note.iter().map(|note| Detail {
                label: i18n::ui("detail.note", lang),
                text: note.get(lang),
            }));
            Entry {
                name: upgraded
                    .map_or(&tool.name, |upgrade| &upgrade.name)
                    .get(lang),
                obtained: upgraded.is_some()
                    || tool.ids.iter().any(|id| unlocked.contains(id.as_str())),
                details,
                journal: None,
                zones: Vec::new(),
                dlc: tool.dlc,
                stats: None,
                color: Some(tool.color.get(lang)),
                counted: tool.counted,
            }
        })
        .collect()
}

fn reelbugs(save: &Value, lang: Lang) -> Vec<Entry> {
    let caught = parse::caught_names(save);
    REELBUGS
        .iter()
        .map(|reelbug| Entry {
            name: reelbug.name.get(lang),
            obtained: caught.contains(reelbug.id.as_str()),
            details: by_lure(&reelbug.spots, lang),
            journal: None,
            zones: Vec::new(),
            dlc: false,
            stats: None,
            color: None,
            counted: true,
        })
        .collect()
}

/// Regroupe les lieux par leurre, dans l'ordre où les leurres apparaissent.
fn by_lure(spots: &[Spot], lang: Lang) -> Vec<Detail> {
    let mut details: Vec<Detail> = Vec::new();
    for spot in spots {
        let lure = spot.lure.get(lang);
        let place = i18n::place(&spot.place, lang);
        match details.iter_mut().find(|d| d.label == lure) {
            Some(detail) => {
                detail.text.push_str(", ");
                detail.text.push_str(&place);
            }
            None => details.push(Detail {
                label: lure,
                text: place,
            }),
        }
    }
    details
}

fn bosses(save: &Value, lang: Lang) -> Vec<Entry> {
    BOSSES
        .iter()
        .map(|boss| Entry {
            name: boss.name.get(lang),
            obtained: boss.rules.iter().any(|rule| match rule {
                Rule::Flag(key) => parse::flag(save, key),
                Rule::Kill(name) => parse::kills(save, name) > 0,
            }),
            details: boss
                .place
                .iter()
                .map(|place| Detail {
                    label: String::new(),
                    text: place.get(lang),
                })
                .collect(),
            journal: None,
            zones: Vec::new(),
            dlc: false,
            stats: Some(boss_stats(save, boss, lang)),
            color: None,
            counted: true,
        })
        .collect()
}

/// La fiche d'un boss est rangée sous son nom français.
fn boss_sheet(boss: &Boss) -> Option<&'static Sheet> {
    BOSS_STATS.get(&boss.name.get(Lang::Fr))
}

fn boss_stats(save: &Value, boss: &Boss, lang: Lang) -> Stats {
    let mut stats = boss_sheet(boss).map(|s| s.stats(lang)).unwrap_or_default();
    // Un boss détecté par un drapeau n'a pas de compteur à lui.
    stats.kills = boss.rules.iter().find_map(|rule| match rule {
        Rule::Kill(name) => Some(parse::kills(save, name)),
        Rule::Flag(_) => None,
    });
    stats
}

/// Un ennemi est obtenu (découvert) dès sa première victoire.
fn enemies(save: &Value, lang: Lang) -> Vec<Entry> {
    ENEMIES
        .iter()
        .map(|enemy| {
            let kills = parse::kills(save, &enemy.id);
            let zones: Vec<String> = enemy
                .zones
                .iter()
                .map(|zone| i18n::place(zone, lang))
                .collect();
            Entry {
                name: enemy.name.get(lang),
                obtained: kills > 0,
                details: vec![Detail {
                    label: String::new(),
                    text: zones.join(", "),
                }],
                journal: Some(Journal {
                    kills,
                    required: enemy.kills,
                    completed: enemy.kills.is_some_and(|required| kills >= required),
                }),
                zones,
                dlc: enemy.dlc,
                stats: Some(
                    ENEMY_STATS
                        .get(&enemy.id)
                        .map(|s| s.stats(lang))
                        .unwrap_or_default(),
                ),
                color: None,
                counted: true,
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
        let list = categories(&save, Lang::Fr);
        assert_eq!(list[0].entries.len(), 60);
        assert_eq!(obtained(&list[0].entries), ["Spindélin"]);
        assert_eq!(list[1].entries.len(), 49);
        assert_eq!(
            obtained(&list[1].entries),
            ["Mère Forestière", "Grandes Volucornes", "Lace Déchue"]
        );
    }

    #[test]
    fn names_the_categories_in_the_chosen_language() {
        let names: Vec<String> = categories(&json!({}), Lang::En)
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(names, ["Reelbugs", "Bosses", "Enemies", "Tools"]);
    }

    #[test]
    fn names_every_boss_in_english() {
        for entry in bosses(&json!({}), Lang::En) {
            assert!(!entry.name.ends_with(" *"), "{}", entry.name);
        }
    }

    #[test]
    fn names_every_enemy_in_english() {
        for entry in enemies(&json!({}), Lang::En) {
            assert!(!entry.name.ends_with(" *"), "{}", entry.name);
        }
    }

    #[test]
    fn names_every_reelbug_and_lure_in_english() {
        for entry in reelbugs(&json!({}), Lang::En) {
            assert!(!entry.name.ends_with(" *"), "{}", entry.name);
            for detail in entry.details {
                assert!(!detail.label.ends_with(" *"), "{}", detail.label);
            }
        }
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
            assert!(boss_sheet(boss).is_some(), "{}", boss.name.get(Lang::Fr));
        }
    }

    #[test]
    fn every_zone_is_a_known_place() {
        let zones = ENEMIES.iter().flat_map(|e| &e.zones);
        let spots = REELBUGS
            .iter()
            .flat_map(|r| r.spots.iter().map(|s| &s.place));
        for name in zones.chain(spots) {
            assert!(i18n::is_place(name), "{name}");
        }
    }

    fn save_with_tools(names: &[&str]) -> Value {
        let list: Vec<Value> = names
            .iter()
            .map(|name| json!({ "Name": name, "Data": { "IsUnlocked": true } }))
            .collect();
        json!({ "playerData": { "Tools": { "savedData": list } } })
    }

    #[test]
    fn counts_every_tool_but_the_two_outside_completion() {
        let list = tools(&json!({}), Lang::Fr);
        assert_eq!(list.len(), 58);
        assert_eq!(list.iter().filter(|e| e.counted).count(), 56);
    }

    #[test]
    fn renames_a_tool_once_upgraded() {
        let list = tools(&save_with_tools(&["Dazzle Bind Upgraded"]), Lang::Fr);
        assert_eq!(obtained(&list), ["Mirosserres"]);
    }

    #[test]
    fn keeps_the_base_name_without_the_upgrade() {
        let list = tools(&save_with_tools(&["Dazzle Bind"]), Lang::Fr);
        assert_eq!(obtained(&list), ["Mirosserre"]);
    }

    #[test]
    fn obtains_a_tool_from_any_of_its_variants() {
        let list = tools(&save_with_tools(&["WebShot Weaver"]), Lang::Fr);
        assert_eq!(obtained(&list), ["Tire-soie"]);
    }

    #[test]
    fn names_every_tool_in_english() {
        for entry in tools(&json!({}), Lang::En) {
            assert!(!entry.name.ends_with(" *"), "{}", entry.name);
        }
    }

    #[test]
    fn gives_each_internal_tool_name_to_one_tool() {
        let mut seen = std::collections::HashSet::new();
        for tool in TOOLS.iter() {
            let upgrade = tool.upgrade.iter().map(|u| &u.id);
            for id in tool.ids.iter().chain(upgrade) {
                assert!(seen.insert(id), "{id}");
            }
        }
    }

    #[test]
    fn completes_an_enemy_at_the_required_kills() {
        let save = json!({ "playerData": { "EnemyJournalKillData": { "list": [
            { "Name": "MossBone Crawler", "Record": { "Kills": 25 } },
            { "Name": "MossBone Fly", "Record": { "Kills": 19 } }
        ]}}});
        let list = enemies(&save, Lang::Fr);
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
