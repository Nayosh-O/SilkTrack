// Programme provisoire pour vérifier la lecture ; il sera remplacé par l'application Tauri.
mod save;

use std::path::PathBuf;
use std::process::ExitCode;

use save::locate::{self, SaveFolder};

fn main() -> ExitCode {
    // Sans argument : détection automatique. Avec argument : dossier choisi à la main.
    let folders = match std::env::args_os().nth(1).map(PathBuf::from) {
        Some(path) => vec![SaveFolder::read(&path)],
        None => locate::default_root()
            .map(|root| locate::find_folders(&root))
            .unwrap_or_default(),
    };

    if folders.iter().all(SaveFolder::is_empty) {
        eprintln!("aucune sauvegarde trouvée");
        return ExitCode::FAILURE;
    }

    for folder in &folders {
        println!("dossier : {}", folder.path.display());
        for (i, slot) in folder.slots.iter().enumerate() {
            let status = match slot {
                None => "vide".to_string(),
                Some(file) => match save::decode::decode_file(file) {
                    Ok(json) => {
                        format!("complétion {}", json["playerData"]["completionPercentage"])
                    }
                    Err(e) => format!("erreur : {e}"),
                },
            };
            println!("  emplacement {} : {status}", i + 1);
        }
    }
    ExitCode::SUCCESS
}
