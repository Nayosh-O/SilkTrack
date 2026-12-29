//! Recherche des sauvegardes (Windows / Steam), en lecture seule.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const SLOT_COUNT: usize = 4;

/// Un dossier de sauvegardes et ses emplacements `user1.dat` à `user4.dat`.
#[derive(Debug)]
pub struct SaveFolder {
    pub path: PathBuf,
    /// `None` pour un emplacement vide.
    pub slots: [Option<PathBuf>; SLOT_COUNT],
}

impl SaveFolder {
    /// Liste les emplacements d'un dossier, détecté ou choisi par le joueur.
    pub fn read(path: &Path) -> Self {
        let slots = std::array::from_fn(|i| {
            let file = path.join(format!("user{}.dat", i + 1));
            file.is_file().then_some(file)
        });
        Self {
            path: path.to_path_buf(),
            slots,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }
}

/// Dossier de Silksong : `%USERPROFILE%\AppData\LocalLow\Team Cherry\Hollow Knight Silksong`.
pub fn default_root() -> Option<PathBuf> {
    let profile = env::var_os("USERPROFILE")?;
    let mut root = PathBuf::from(profile);
    root.extend([
        "AppData",
        "LocalLow",
        "Team Cherry",
        "Hollow Knight Silksong",
    ]);
    Some(root)
}

/// Renvoie les dossiers Steam (nom numérique) qui contiennent au moins une sauvegarde.
/// La liste est vide si le dossier du jeu est absent ou illisible.
pub fn find_folders(root: &Path) -> Vec<SaveFolder> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };

    let mut folders: Vec<SaveFolder> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && is_steam_id(path))
        .map(|path| SaveFolder::read(&path))
        .filter(|folder| !folder.is_empty())
        .collect();
    folders.sort_by(|a, b| a.path.cmp(&b.path));
    folders
}

fn is_steam_id(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Crée une arborescence temporaire de fichiers vides.
    fn fake_root(name: &str, files: &[&str]) -> PathBuf {
        let root = env::temp_dir().join(format!("silktrack-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        for file in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, []).unwrap();
        }
        root
    }

    #[test]
    fn lists_only_the_existing_slots() {
        let root = fake_root(
            "slots",
            &["123/user1.dat", "123/user3.dat", "123/user1.dat.bak1"],
        );
        let folder = SaveFolder::read(&root.join("123"));

        let present: Vec<bool> = folder.slots.iter().map(Option::is_some).collect();
        assert_eq!(present, [true, false, true, false]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn keeps_only_steam_folders_with_saves() {
        let root = fake_root(
            "folders",
            &[
                "222/user2.dat",
                "111/user1.dat",
                "333/notes.txt",
                "default/user1.dat",
            ],
        );
        let names: Vec<_> = find_folders(&root)
            .iter()
            .map(|f| f.path.file_name().unwrap().to_owned())
            .collect();

        assert_eq!(names, ["111", "222"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn returns_nothing_when_the_game_folder_is_missing() {
        assert!(find_folders(Path::new("dossier-inexistant")).is_empty());
    }
}
