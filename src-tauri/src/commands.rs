//! Fonctions appelées par l'interface.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use notify::RecommendedWatcher;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::i18n::{self, Lang};
use crate::save::locate::{self, SaveFolder};
use crate::save::parse::Profile;
use crate::save::{decode, parse, watch};
use crate::{progress, zones};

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
    /// Nom du dossier (identifiant Steam), ou du fichier choisi.
    name: String,
    path: String,
    /// Un fichier choisi par le joueur : un seul emplacement, sans numéro.
    file: bool,
    /// `None` pour un emplacement vide.
    slots: Vec<Option<Slot>>,
}

/// Dossiers de sauvegardes trouvés automatiquement.
#[tauri::command]
pub async fn detect_folders(lang: Lang) -> Vec<Folder> {
    locate::default_root()
        .map(|root| locate::find_folders(&root))
        .unwrap_or_default()
        .iter()
        .map(|folder| describe_folder(folder, lang))
        .collect()
}

/// Dossier ou fichier (`.dat`, `.json`) choisi par le joueur ; `None` pour un dossier sans sauvegarde.
/// Un fichier illisible donne un emplacement en erreur.
#[tauri::command]
pub async fn read_path(path: PathBuf, lang: Lang) -> Option<Folder> {
    if path.is_file() {
        return Some(describe_file(&path, lang));
    }
    let folder = SaveFolder::read(&path);
    (!folder.is_empty()).then(|| describe_folder(&folder, lang))
}

/// Envoie `save-changed` à l'interface quand une sauvegarde du dossier, ou le fichier choisi, change.
/// Remplace la surveillance précédente.
#[tauri::command]
pub fn watch_path(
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

/// Progression de chaque catégorie dans la sauvegarde d'un emplacement.
#[tauri::command]
pub async fn read_progress(file: PathBuf, lang: Lang) -> Result<Vec<progress::Category>, String> {
    let save = decode::read_save(&file).map_err(|e| e.to_string())?;
    Ok(progress::categories(&save, lang))
}

/// Ferme l'application.
#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}

fn describe_folder(folder: &SaveFolder, lang: Lang) -> Folder {
    let name = folder.path.file_name().unwrap_or(folder.path.as_os_str());
    Folder {
        name: name.to_string_lossy().into_owned(),
        path: folder.path.display().to_string(),
        file: false,
        slots: folder
            .slots
            .iter()
            .map(|file| file.as_deref().map(|file| describe_slot(file, lang)))
            .collect(),
    }
}

fn describe_file(file: &Path, lang: Lang) -> Folder {
    let name = file.file_name().unwrap_or(file.as_os_str());
    Folder {
        name: name.to_string_lossy().into_owned(),
        path: file.display().to_string(),
        file: true,
        slots: vec![Some(describe_slot(file, lang))],
    }
}

fn describe_slot(file: &Path, lang: Lang) -> Slot {
    let save = match decode::read_save(file) {
        Ok(save) => save,
        Err(e) => {
            return Slot::Error {
                message: e.to_string(),
            }
        }
    };
    match parse::parse_profile(&save) {
        Ok(profile) => {
            let place = zones::place_name(profile.map_zone, profile.extra_rest_zone, lang);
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

/// Textes de l'interface dans une langue.
#[tauri::command]
pub fn ui_texts(lang: Lang) -> HashMap<String, String> {
    i18n::ui_texts(lang)
}

/// Langues disponibles et avancement de leur traduction.
#[tauri::command]
pub fn languages() -> Vec<i18n::Language> {
    i18n::languages(progress::texts())
}
