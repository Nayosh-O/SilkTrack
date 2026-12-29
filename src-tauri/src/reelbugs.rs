//! Liste des Reelbugs, lue dans `data/reelbugs.json` (intégré à la compilation).

use std::collections::HashSet;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

/// Un lieu de pêche et le leurre qu'il demande.
#[derive(Deserialize, Serialize, Clone)]
pub struct Spot {
    pub place: String,
    pub lure: String,
}

#[derive(Deserialize)]
struct Reelbug {
    /// Nom interne, tel qu'il est écrit dans la sauvegarde.
    id: String,
    name: String,
    spots: Vec<Spot>,
}

/// Un Reelbug et son statut dans une partie.
#[derive(Serialize)]
pub struct Entry {
    pub name: String,
    pub spots: Vec<Spot>,
    pub obtained: bool,
}

static REELBUGS: LazyLock<Vec<Reelbug>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../data/reelbugs.json"))
        .expect("data/reelbugs.json invalide")
});

/// La liste complète, avec le statut de chacun d'après les noms présents dans la sauvegarde.
pub fn entries(caught: &HashSet<&str>) -> Vec<Entry> {
    REELBUGS
        .iter()
        .map(|r| Entry {
            name: r.name.clone(),
            spots: r.spots.clone(),
            obtained: caught.contains(r.id.as_str()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_sixty_reelbugs_with_their_status() {
        let list = entries(&HashSet::from(["Reelbug Spindle", "Inconnu"]));
        assert_eq!(list.len(), 60);
        assert_eq!(list.iter().filter(|e| e.obtained).count(), 1);
    }
}
