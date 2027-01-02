//! Catégories du tableau de bord, décrites dans `data/` (intégré à la compilation).

use std::collections::{HashMap, HashSet};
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
    /// Fiche de la quête, pour les quêtes.
    pub quest: Option<QuestSheet>,
    /// Fiche de l'amélioration, pour les améliorations.
    pub upgrade: Option<UpgradeSheet>,
    /// Fiche du Reelbug, pour les Reelbugs.
    pub reelbug: Option<ReelbugSheet>,
    /// Fiche de la puce, pour les puces perdues.
    pub flea: Option<FleaSheet>,
}

/// Fiche d'une puce perdue ; un champ absent n'est pas connu.
#[derive(Serialize)]
pub struct FleaSheet {
    pub act: u8,
    pub area: String,
    pub how: Option<String>,
    pub needs: Vec<String>,
}

/// Fiche d'un Reelbug : taille, difficulté, niveau de récompense et chances de pêche.
#[derive(Serialize)]
pub struct ReelbugSheet {
    pub size: String,
    pub difficulty: String,
    pub tier: String,
    /// Conseil écrit pour SilkTrack, s'il apporte une information que la fiche ne donne pas.
    pub tip: Option<String>,
    /// Lieux de pêche groupés par leurre, dans l'ordre : Lance-Ligne, lave, Sang-de-vie.
    pub lures: Vec<LureGroup>,
}

#[derive(Serialize)]
pub struct LureGroup {
    pub lure: String,
    pub spots: Vec<Catch>,
}

/// Chance de pêcher le Reelbug à un endroit, en pourcentage.
#[derive(Serialize)]
pub struct Catch {
    pub place: String,
    /// Bassin précis dans le lieu : « Grotte extérieure »…
    pub pool: Option<String>,
    pub chance: f64,
}

/// Fiche d'une amélioration ; un champ absent n'est pas connu.
#[derive(Serialize)]
pub struct UpgradeSheet {
    /// Clé de la sous-catégorie : `needle`, `mask`…
    pub section: String,
    pub section_name: String,
    pub act: u8,
    pub area: String,
    /// `merchant`, `wish` ou `world`.
    pub source: String,
    pub source_name: String,
    pub how: Option<String>,
    pub needs: Vec<String>,
}

/// Fiche d'une quête ; un champ absent n'est pas connu.
#[derive(Serialize)]
pub struct QuestSheet {
    /// `main`, `side` ou `wish`.
    pub kind: String,
    /// Type dans la langue choisie.
    pub kind_name: String,
    pub act: u8,
    pub area: String,
    pub giver: Option<String>,
    pub goal: Option<String>,
    pub needs: Vec<String>,
    pub reward: Option<String>,
    pub note: Option<String>,
    /// La quête peut être manquée.
    pub missable: bool,
    /// La quête n'existe qu'en mode Âme d'acier.
    pub steel: bool,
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
    /// `small`, `medium` ou `large`.
    size: String,
    /// `easy`, `normal` ou `hard`.
    difficulty: String,
    /// `common`, `uncommon` ou `rare`.
    tier: String,
    tip: Option<Text>,
    /// Déjà rangés par leurre, puis par chance décroissante.
    spots: Vec<Spot>,
}

/// Un endroit où le Reelbug mord, avec le leurre qu'il demande.
#[derive(Deserialize)]
struct Spot {
    /// Nom d'un lieu de `data/places.json`.
    place: String,
    pool: Option<Text>,
    /// `linecaster`, `lava` ou `lifeblood`.
    lure: String,
    chance: f64,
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
    /// Quête terminée (`QuestCompletionData`), par son nom interne.
    Quest(String),
    /// Nombre de `playerData` au moins égal à la valeur : `["nailUpgrades", 2]`.
    Min(String, u64),
    /// Objet d'une salle déjà pris : `["Crawl_02", "Heart Piece"]`.
    Scene(String, String),
    /// Outil ou compétence de soie débloqué (`Tools`), par son nom interne.
    Tool(String),
}

impl Rule {
    fn met(&self, save: &Value, quests: &HashSet<&str>) -> bool {
        match self {
            Rule::Flag(key) => parse::flag(save, key),
            Rule::Kill(name) => parse::kills(save, name) > 0,
            Rule::Quest(name) => quests.contains(name.as_str()),
            Rule::Min(key, value) => parse::number(save, key) >= *value,
            Rule::Scene(scene, id) => parse::scene_flag(save, scene, id),
            Rule::Tool(name) => parse::unlocked_tools(save).contains(name.as_str()),
        }
    }
}

/// Sous-catégorie des améliorations : aiguille, fragments de masque…
#[derive(Deserialize)]
struct UpgradeSection {
    key: String,
    name: Text,
    items: Vec<UpgradeItem>,
}

#[derive(Deserialize)]
struct UpgradeItem {
    /// L'amélioration est obtenue dès qu'une des règles est vraie.
    rules: Vec<Rule>,
    name: Text,
    act: u8,
    /// Nom d'un lieu de `data/places.json`.
    area: String,
    /// `merchant`, `wish` ou `world`.
    source: String,
    how: Option<Text>,
    #[serde(default)]
    needs: Vec<Text>,
}

#[derive(Deserialize)]
struct Quest {
    /// La quête est terminée dès qu'une des règles est vraie.
    rules: Vec<Rule>,
    name: Text,
    /// `main`, `side` ou `wish`.
    #[serde(rename = "type")]
    kind: String,
    act: u8,
    /// Nom d'un lieu de `data/places.json`.
    area: String,
    giver: Option<Text>,
    goal: Option<Text>,
    #[serde(default)]
    needs: Vec<Text>,
    reward: Option<Text>,
    note: Option<Text>,
    #[serde(default)]
    dlc: bool,
    #[serde(default)]
    missable: bool,
    #[serde(default)]
    steel: bool,
}

#[derive(Deserialize)]
struct Flea {
    /// Booléen de `playerData` : vrai quand la puce est sauvée.
    flag: String,
    name: Text,
    act: u8,
    /// Nom d'un lieu de `data/places.json`.
    area: String,
    how: Option<Text>,
    /// Une alternative s'écrit dans un seul texte : « Pas rapide ou Cape flottante ».
    #[serde(default)]
    needs: Vec<Text>,
}

static FLEAS: LazyLock<Vec<Flea>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/fleas.json")).expect("data/fleas.json invalide")
});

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

static QUESTS: LazyLock<Vec<Quest>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/quests.json")).expect("data/quests.json invalide")
});

static UPGRADES: LazyLock<Vec<UpgradeSection>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/upgrades.json"))
        .expect("data/upgrades.json invalide")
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
        category("category.quests", quests(save, lang)),
        category("category.upgrades", upgrades(save, lang)),
        category("category.fleas", fleas(save, lang)),
    ]
}

/// Tous les textes traduisibles des catégories (hors lieux de `data/places.json`).
pub fn texts() -> impl Iterator<Item = &'static Text> {
    let reelbugs = REELBUGS.iter().flat_map(|r| {
        std::iter::once(&r.name)
            .chain(&r.tip)
            .chain(r.spots.iter().filter_map(|s| s.pool.as_ref()))
    });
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
    let quests = QUESTS.iter().flat_map(|q| {
        std::iter::once(&q.name)
            .chain(&q.giver)
            .chain(&q.goal)
            .chain(&q.needs)
            .chain(&q.reward)
            .chain(&q.note)
    });
    let upgrades = UPGRADES.iter().flat_map(|section| {
        std::iter::once(&section.name).chain(section.items.iter().flat_map(|item| {
            std::iter::once(&item.name)
                .chain(&item.how)
                .chain(&item.needs)
        }))
    });
    let fleas = FLEAS
        .iter()
        .flat_map(|f| std::iter::once(&f.name).chain(&f.how).chain(&f.needs));
    reelbugs
        .chain(bosses)
        .chain(enemies)
        .chain(sheets)
        .chain(tools)
        .chain(quests)
        .chain(upgrades)
        .chain(fleas)
}

/// Une puce est trouvée quand son drapeau est vrai.
fn fleas(save: &Value, lang: Lang) -> Vec<Entry> {
    FLEAS
        .iter()
        .map(|flea| {
            let area = i18n::place(&flea.area, lang);
            Entry {
                name: flea.name.get(lang),
                obtained: parse::flag(save, &flea.flag),
                details: Vec::new(),
                journal: None,
                zones: vec![area.clone()],
                dlc: false,
                stats: None,
                color: None,
                counted: true,
                quest: None,
                upgrade: None,
                reelbug: None,
                flea: Some(FleaSheet {
                    act: flea.act,
                    area,
                    how: flea.how.as_ref().map(|how| how.get(lang)),
                    needs: flea.needs.iter().map(|need| need.get(lang)).collect(),
                }),
            }
        })
        .collect()
}

fn quests(save: &Value, lang: Lang) -> Vec<Entry> {
    let completed = parse::completed_quests(save);
    let text = |field: &Option<Text>| field.as_ref().map(|t| t.get(lang));
    QUESTS
        .iter()
        .map(|quest| {
            let area = i18n::place(&quest.area, lang);
            Entry {
                name: quest.name.get(lang),
                obtained: quest.rules.iter().any(|rule| rule.met(save, &completed)),
                details: Vec::new(),
                journal: None,
                zones: vec![area.clone()],
                dlc: quest.dlc,
                stats: None,
                color: None,
                counted: true,
                quest: Some(QuestSheet {
                    kind: quest.kind.clone(),
                    kind_name: i18n::ui(&format!("quest.type.{}", quest.kind), lang),
                    act: quest.act,
                    area,
                    giver: text(&quest.giver),
                    goal: text(&quest.goal),
                    needs: quest.needs.iter().map(|need| need.get(lang)).collect(),
                    reward: text(&quest.reward),
                    note: text(&quest.note),
                    missable: quest.missable,
                    steel: quest.steel,
                }),
                upgrade: None,
                reelbug: None,
                flea: None,
            }
        })
        .collect()
}

/// Toutes les améliorations à la suite ; l'interface les range par sous-catégorie.
fn upgrades(save: &Value, lang: Lang) -> Vec<Entry> {
    let completed = parse::completed_quests(save);
    UPGRADES
        .iter()
        .flat_map(|section| section.items.iter().map(move |item| (section, item)))
        .map(|(section, item)| {
            let area = i18n::place(&item.area, lang);
            Entry {
                name: item.name.get(lang),
                obtained: item.rules.iter().any(|rule| rule.met(save, &completed)),
                details: Vec::new(),
                journal: None,
                zones: vec![area.clone()],
                dlc: false,
                stats: None,
                color: None,
                counted: true,
                quest: None,
                upgrade: Some(UpgradeSheet {
                    section: section.key.clone(),
                    section_name: section.name.get(lang),
                    act: item.act,
                    area,
                    source: item.source.clone(),
                    source_name: i18n::ui(&format!("upgrade.source.{}", item.source), lang),
                    how: item.how.as_ref().map(|how| how.get(lang)),
                    needs: item.needs.iter().map(|need| need.get(lang)).collect(),
                }),
                reelbug: None,
                flea: None,
            }
        })
        .collect()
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
                quest: None,
                upgrade: None,
                reelbug: None,
                flea: None,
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
            details: Vec::new(),
            journal: None,
            zones: Vec::new(),
            dlc: false,
            stats: None,
            color: None,
            counted: true,
            quest: None,
            upgrade: None,
            reelbug: Some(reelbug_sheet(reelbug, lang)),
            flea: None,
        })
        .collect()
}

fn reelbug_sheet(reelbug: &Reelbug, lang: Lang) -> ReelbugSheet {
    let word = |kind: &str, key: &str| i18n::ui(&format!("reelbug.{kind}.{key}"), lang);
    ReelbugSheet {
        size: word("size", &reelbug.size),
        difficulty: word("difficulty", &reelbug.difficulty),
        tier: word("tier", &reelbug.tier),
        tip: reelbug.tip.as_ref().map(|tip| tip.get(lang)),
        lures: by_lure(&reelbug.spots, lang),
    }
}

/// Regroupe les endroits par leurre, dans l'ordre où les leurres apparaissent.
fn by_lure(spots: &[Spot], lang: Lang) -> Vec<LureGroup> {
    let mut groups: Vec<LureGroup> = Vec::new();
    for spot in spots {
        let lure = i18n::ui(&format!("lure.{}", spot.lure), lang);
        let catch = Catch {
            place: i18n::place(&spot.place, lang),
            pool: spot.pool.as_ref().map(|pool| pool.get(lang)),
            chance: spot.chance,
        };
        match groups.iter_mut().find(|g| g.lure == lure) {
            Some(group) => group.spots.push(catch),
            None => groups.push(LureGroup {
                lure,
                spots: vec![catch],
            }),
        }
    }
    groups
}

fn bosses(save: &Value, lang: Lang) -> Vec<Entry> {
    let quests = parse::completed_quests(save);
    BOSSES
        .iter()
        .map(|boss| Entry {
            name: boss.name.get(lang),
            obtained: boss.rules.iter().any(|rule| rule.met(save, &quests)),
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
            quest: None,
            upgrade: None,
            reelbug: None,
            flea: None,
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
        _ => None,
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
                quest: None,
                upgrade: None,
                reelbug: None,
                flea: None,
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
        assert_eq!(
            names,
            [
                "Reelbugs",
                "Bosses",
                "Enemies",
                "Tools",
                "Quests",
                "Upgrades",
                "Lost Fleas"
            ]
        );
    }

    #[test]
    fn obtains_upgrades_from_a_number_a_room_a_quest_or_a_tool() {
        let save = json!({
            "playerData": {
                "nailUpgrades": 2,
                "Tools": { "savedData": [
                    { "Name": "Parry", "Data": { "IsUnlocked": true } },
                    { "Name": "Silk Bomb", "Data": { "IsUnlocked": false } }
                ]},
                "QuestCompletionData": { "savedData": [
                    { "Name": "Beastfly Hunt", "Data": { "IsCompleted": true } }
                ]}
            },
            "sceneData": { "persistentBools": { "serializedList": [
                { "SceneName": "Crawl_02", "ID": "Heart Piece", "Value": true }
            ]}}
        });
        let list = upgrades(&save, Lang::En);
        assert_eq!(list.len(), 79);
        assert_eq!(
            obtained(&list),
            [
                "Sharpened Needle",
                "Shining Needle",
                "Mask Shard #2",
                "Mask Shard #7",
                "Cross Stitch"
            ]
        );
    }

    #[test]
    fn splits_the_upgrades_into_seven_sections() {
        let sizes: Vec<(&str, usize)> = UPGRADES
            .iter()
            .map(|s| (s.key.as_str(), s.items.len()))
            .collect();
        assert_eq!(
            sizes,
            [
                ("needle", 4),
                ("pouch", 4),
                ("kit", 4),
                ("mask", 20),
                ("spool", 18),
                ("locket", 23),
                ("silk", 6)
            ]
        );
    }

    #[test]
    fn finishes_a_quest_from_the_save_a_flag_or_a_kill() {
        let save = json!({ "playerData": {
            "HasMelodyConductor": true,
            "QuestCompletionData": { "savedData": [
                { "Name": "Journal", "Data": { "IsCompleted": true } },
                { "Name": "Fine Pins", "Data": { "IsCompleted": false } }
            ]},
            "EnemyJournalKillData": { "list": [
                { "Name": "Lost Lace", "Record": { "Kills": 1 } }
            ]}
        }});
        let list = quests(&save, Lang::En);
        assert_eq!(list.len(), 85);
        assert_eq!(
            obtained(&list),
            ["Last Dive", "Conductor's Melody", "Bugs of Pharloom"]
        );
    }

    #[test]
    fn describes_every_quest_in_english() {
        for entry in quests(&json!({}), Lang::En) {
            let quest = entry.quest.unwrap();
            assert!(!entry.name.ends_with(" *"), "{}", entry.name);
            assert!(!quest.area.ends_with(" *"), "{}", quest.area);
            assert!(!quest.kind_name.starts_with("quest."), "{}", quest.kind);
            assert!((1..=3).contains(&quest.act), "{}", entry.name);
        }
    }

    #[test]
    fn names_each_quest_once() {
        let mut seen = HashSet::new();
        for quest in QUESTS.iter() {
            assert!(
                seen.insert(quest.name.get(Lang::En)),
                "{}",
                quest.name.get(Lang::En)
            );
        }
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
    fn names_every_reelbug_lure_and_pool_in_both_languages() {
        for lang in [Lang::En, Lang::Fr] {
            for entry in reelbugs(&json!({}), lang) {
                let sheet = entry.reelbug.unwrap();
                let mut words = vec![sheet.size, sheet.difficulty, sheet.tier];
                words.extend(sheet.tip);
                for group in sheet.lures {
                    words.push(group.lure);
                    words.extend(group.spots.into_iter().filter_map(|s| s.pool));
                }
                if lang == Lang::En {
                    words.push(entry.name);
                }
                for word in words {
                    assert!(!word.ends_with(" *") && !word.is_empty(), "{word}");
                }
            }
        }
    }

    #[test]
    fn groups_the_catch_chances_by_lure() {
        let list = reelbugs(&json!({}), Lang::En);
        assert_eq!(list.len(), 60);
        let sheet = |name: &str| {
            list.iter()
                .find(|e| e.name == name)
                .and_then(|e| e.reelbug.as_ref())
                .unwrap()
        };
        let floonid = sheet("Floonid");
        assert_eq!(
            (
                floonid.size.as_str(),
                floonid.difficulty.as_str(),
                floonid.tier.as_str()
            ),
            ("Small", "Hard", "Rare")
        );
        assert!(floonid.tip.is_none());
        assert_eq!(floonid.lures.len(), 1);
        let first = &floonid.lures[0].spots[0];
        assert_eq!(
            (first.place.as_str(), first.pool.as_deref(), first.chance),
            ("Bilewater", Some("Outer cave"), 35.3)
        );
        let lures: Vec<&str> = sheet("Plasmified Squibble")
            .lures
            .iter()
            .map(|g| g.lure.as_str())
            .collect();
        assert_eq!(lures, ["Lifeblood Lure"]);
        let chask: Vec<&str> = sheet("Chask")
            .lures
            .iter()
            .map(|g| g.lure.as_str())
            .collect();
        assert_eq!(chask, ["Linecaster Lure", "Lava Lure"]);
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
        let areas = QUESTS.iter().map(|q| &q.area);
        let upgrades = UPGRADES
            .iter()
            .flat_map(|s| s.items.iter().map(|i| &i.area));
        let fleas = FLEAS.iter().map(|f| &f.area);
        for name in zones.chain(spots).chain(areas).chain(upgrades).chain(fleas) {
            assert!(i18n::is_place(name), "{name}");
        }
    }

    #[test]
    fn finds_a_flea_from_its_flag_only() {
        let save = json!({ "playerData": {
            "SavedFlea_Bone_06": true,
            "SavedFlea_Dock_16": false
        }});
        let list = fleas(&save, Lang::En);
        assert_eq!(list.len(), 30);
        assert_eq!(obtained(&list), ["Lost Flea · The Marrow"]);
    }

    #[test]
    fn finds_the_giant_flea_kratt_and_vog_from_their_own_flags() {
        let save = json!({ "playerData": {
            "tamedGiantFlea": true,
            "CaravanLechReturnedToCaravan": true,
            "MetTroupeHunterWild": true,
            "uncagedGiantFlea": true,
            "CaravanLechSaved": true
        }});
        assert_eq!(
            obtained(&fleas(&save, Lang::En)),
            [
                "Lost Flea · Memorium (Giant Flea)",
                "Lost Flea · Greymoor (Kratt)",
                "Lost Flea · Putrified Ducts (Vog)"
            ]
        );
    }

    #[test]
    fn describes_every_flea_in_english() {
        for entry in fleas(&json!({}), Lang::En) {
            let flea = entry.flea.unwrap();
            let mut words = vec![entry.name, flea.how.unwrap_or_default()];
            words.extend(flea.needs);
            for word in words {
                assert!(!word.ends_with(" *") && !word.is_empty(), "{word}");
            }
            assert!((1..=2).contains(&flea.act));
        }
    }

    #[test]
    fn uses_each_flea_flag_once() {
        let mut seen = HashSet::new();
        for flea in FLEAS.iter() {
            assert!(seen.insert(&flea.flag), "{}", flea.flag);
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
