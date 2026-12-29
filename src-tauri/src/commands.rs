//! Fonctions appelées par l'interface.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use notify::RecommendedWatcher;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::save::locate::{self, SaveFolder};
use crate::save::parse::Profile;
use crate::save::{decode, parse, watch};
use crate::{reelbugs, zones};

/// Surveillance du dossier affiché.
#[derive(Default)]
pub struct Watching(Mutex<Option<RecommendedWatcher>>);

/// Un emplacement occupé : lisible, ou non.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Slot {
    Ok {
        profile: Profile,
        /// Nom du lieu de la sauvegarde, ou ses numéros s'il est inconnu.
        place: String,
        /// Fichier de l'emplacement, pour en demander le détail.
        file: PathBuf,
    },
    Error {
        message: String,
    },
}

#[derive(Serialize)]
pub struct Folder {
    /// Nom du dossier (identifiant Steam).
    name: String,
    path: String,
    /// `None` pour un emplacement vide.
    slots: Vec<Option<Slot>>,
}

/// Dossiers de sauvegardes trouvés automatiquement.
#[tauri::command]
pub async fn detect_folders() -> Vec<Folder> {
    locate::default_root()
        .map(|root| locate::find_folders(&root))
        .unwrap_or_default()
        .iter()
        .map(describe_folder)
        .collect()
}

/// Dossier choisi par le joueur ; `None` s'il ne contient aucune sauvegarde.
#[tauri::command]
pub async fn read_folder(path: PathBuf) -> Option<Folder> {
    let folder = SaveFolder::read(&path);
    (!folder.is_empty()).then(|| describe_folder(&folder))
}

/// Envoie `save-changed` à l'interface quand une sauvegarde du dossier change.
/// Remplace la surveillance précédente.
#[tauri::command]
pub fn watch_folder(
    path: PathBuf,
    app: AppHandle,
    watching: State<'_, Watching>,
) -> Result<(), String> {
    let watcher = watch::watch(&path, move || {
        let _ = app.emit("save-changed", ());
    })
    .map_err(|e| e.to_string())?;
    *watching.0.lock().map_err(|e| e.to_string())? = Some(watcher);
    Ok(())
}

/// Statut de chaque Reelbug dans la sauvegarde d'un emplacement.
#[tauri::command]
pub async fn read_reelbugs(file: PathBuf) -> Result<Vec<reelbugs::Entry>, String> {
    let save = decode::decode_file(&file).map_err(|e| e.to_string())?;
    Ok(reelbugs::entries(&parse::caught_names(&save)))
}

/// Ferme l'application.
#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

fn describe_folder(folder: &SaveFolder) -> Folder {
    let name = folder.path.file_name().unwrap_or(folder.path.as_os_str());
    Folder {
        name: name.to_string_lossy().into_owned(),
        path: folder.path.display().to_string(),
        slots: folder
            .slots
            .iter()
            .map(|file| file.as_deref().map(describe_slot))
            .collect(),
    }
}

fn describe_slot(file: &Path) -> Slot {
    let save = match decode::decode_file(file) {
        Ok(save) => save,
        Err(e) => {
            return Slot::Error {
                message: e.to_string(),
            }
        }
    };
    match parse::parse_profile(&save) {
        Ok(profile) => {
            let place = zones::place_name(profile.map_zone, profile.extra_rest_zone);
            Slot::Ok {
                profile,
                place,
                file: file.to_path_buf(),
            }
        }
        Err(e) => Slot::Error {
            message: e.to_string(),
        },
    }
}
