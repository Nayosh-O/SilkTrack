//! Extraction des informations d'une sauvegarde décodée.

use std::collections::HashSet;
use std::fmt;

use serde::Serialize;
use serde_json::Value;

/// Informations affichées sur un emplacement de sauvegarde.
#[derive(Debug, PartialEq, Serialize)]
pub struct Profile {
    /// Nombre de masques.
    pub max_health: u64,
    pub silk_max: u64,
    pub rosaries: u64,
    pub shell_shards: u64,
    /// Pourcentage calculé par le jeu.
    pub completion: f64,
    /// Temps de jeu en secondes.
    pub play_time: f64,
    /// Numéros de zone du jeu, qui désignent le lieu de la sauvegarde.
    pub map_zone: u64,
    pub extra_rest_zone: u64,
}

/// Clé absente de `playerData`, ou d'un type inattendu.
#[derive(Debug)]
pub struct ParseError(&'static str);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "donnée absente ou invalide : {}", self.0)
    }
}

impl std::error::Error for ParseError {}

pub fn parse_profile(save: &Value) -> Result<Profile, ParseError> {
    let player = &save["playerData"];
    let integer = |key| player[key].as_u64().ok_or(ParseError(key));
    let decimal = |key| player[key].as_f64().ok_or(ParseError(key));

    Ok(Profile {
        max_health: integer("maxHealth")?,
        silk_max: integer("silkMax")?,
        rosaries: integer("geo")?,
        shell_shards: integer("ShellShards")?,
        completion: decimal("completionPercentage")?,
        play_time: decimal("playTime")?,
        map_zone: integer("mapZone")?,
        extra_rest_zone: integer("extraRestZone")?,
    })
}

/// Noms internes des objets pêchés : encore sur soi (`Collectables`) ou déjà déposés.
/// Le résultat contient aussi les autres objets de `Collectables`.
pub fn caught_names(save: &Value) -> HashSet<&str> {
    ["Collectables", "ReelbugsDeposited"]
        .iter()
        .filter_map(|key| save["playerData"][key]["savedData"].as_array())
        .flatten()
        .filter_map(|item| item["Name"].as_str())
        .collect()
}

/// Noms internes des outils débloqués (`Tools`), y compris les compétences de soie.
/// Un outil caché (`IsHidden`) reste débloqué : c'est le cas d'un outil remplacé par son amélioration.
pub fn unlocked_tools(save: &Value) -> HashSet<&str> {
    save["playerData"]["Tools"]["savedData"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|tool| tool["Data"]["IsUnlocked"].as_bool() == Some(true))
        .filter_map(|tool| tool["Name"].as_str())
        .collect()
}

/// Noms internes des quêtes terminées (`QuestCompletionData`, `IsCompleted`).
pub fn completed_quests(save: &Value) -> HashSet<&str> {
    save["playerData"]["QuestCompletionData"]["savedData"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|quest| quest["Data"]["IsCompleted"].as_bool() == Some(true))
        .filter_map(|quest| quest["Name"].as_str())
        .collect()
}

/// Nombre entier de `playerData` ; zéro s'il est absent.
pub fn number(save: &Value, key: &str) -> u64 {
    save["playerData"][key].as_u64().unwrap_or(0)
}

/// Objet d'une salle déjà pris ou activé (`sceneData.persistentBools`) ; faux s'il est absent.
pub fn scene_flag(save: &Value, scene: &str, id: &str) -> bool {
    save["sceneData"]["persistentBools"]["serializedList"]
        .as_array()
        .and_then(|list| {
            list.iter()
                .find(|item| item["SceneName"] == scene && item["ID"] == id)
        })
        .and_then(|item| item["Value"].as_bool())
        .unwrap_or(false)
}

/// Booléen de `playerData` ; faux s'il est absent.
pub fn flag(save: &Value, key: &str) -> bool {
    save["playerData"][key].as_bool().unwrap_or(false)
}

/// Nombre de victoires contre un ennemi d'après le journal de chasse.
pub fn kills(save: &Value, name: &str) -> u64 {
    save["playerData"]["EnemyJournalKillData"]["list"]
        .as_array()
        .and_then(|list| list.iter().find(|enemy| enemy["Name"] == name))
        .and_then(|enemy| enemy["Record"]["Kills"].as_u64())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn save() -> Value {
        json!({ "playerData": {
            "maxHealth": 9, "silkMax": 18, "geo": 2509, "ShellShards": 800,
            "completionPercentage": 103.0, "playTime": 228590.875,
            "mapZone": 38, "extraRestZone": 8
        }})
    }

    #[test]
    fn reads_the_profile_fields() {
        let profile = parse_profile(&save()).unwrap();
        assert_eq!(
            profile,
            Profile {
                max_health: 9,
                silk_max: 18,
                rosaries: 2509,
                shell_shards: 800,
                completion: 103.0,
                play_time: 228590.875,
                map_zone: 38,
                extra_rest_zone: 8,
            }
        );
    }

    #[test]
    fn gathers_held_and_deposited_names() {
        let save = json!({ "playerData": {
            "Collectables": { "savedData": [{ "Name": "A" }] },
            "ReelbugsDeposited": { "savedData": [{ "Name": "B" }, { "Name": "A" }] }
        }});
        assert_eq!(caught_names(&save), HashSet::from(["A", "B"]));
    }

    #[test]
    fn keeps_only_unlocked_tools() {
        let save = json!({ "playerData": { "Tools": { "savedData": [
            { "Name": "Compass", "Data": { "IsUnlocked": true, "IsHidden": false } },
            { "Name": "Dazzle Bind", "Data": { "IsUnlocked": true, "IsHidden": true } },
            { "Name": "Tack", "Data": { "IsUnlocked": false, "IsHidden": false } }
        ]}}});
        assert_eq!(
            unlocked_tools(&save),
            HashSet::from(["Compass", "Dazzle Bind"])
        );
    }

    #[test]
    fn keeps_only_completed_quests() {
        let save = json!({ "playerData": { "QuestCompletionData": { "savedData": [
            { "Name": "Journal", "Data": { "IsAccepted": true, "IsCompleted": true } },
            { "Name": "Fine Pins", "Data": { "IsAccepted": true, "IsCompleted": false } }
        ]}}});
        assert_eq!(completed_quests(&save), HashSet::from(["Journal"]));
    }

    #[test]
    fn reads_a_room_object() {
        let save = json!({ "sceneData": { "persistentBools": { "serializedList": [
            { "SceneName": "Crawl_02", "ID": "Heart Piece", "Value": true },
            { "SceneName": "Peak_04c", "ID": "Heart Piece", "Value": false }
        ]}}});
        assert!(scene_flag(&save, "Crawl_02", "Heart Piece"));
        assert!(!scene_flag(&save, "Peak_04c", "Heart Piece"));
        assert!(!scene_flag(&save, "Dock_08", "Heart Piece"));
    }

    #[test]
    fn reports_the_missing_key() {
        let mut save = save();
        save["playerData"].as_object_mut().unwrap().remove("geo");
        let error = parse_profile(&save).unwrap_err();
        assert_eq!(error.to_string(), "donnée absente ou invalide : geo");
    }
}
