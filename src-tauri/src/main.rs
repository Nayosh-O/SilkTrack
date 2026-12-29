// Programme provisoire pour vérifier la lecture ; il sera remplacé par l'application Tauri.
mod save;

use std::path::{Path, PathBuf};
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
                Some(file) => describe(file),
            };
            println!("  emplacement {} : {status}", i + 1);
        }
    }
    ExitCode::SUCCESS
}

fn describe(file: &Path) -> String {
    let save = match save::decode::decode_file(file) {
        Ok(save) => save,
        Err(e) => return format!("erreur : {e}"),
    };
    match save::parse::parse_profile(&save) {
        Ok(p) => {
            let minutes = (p.play_time / 60.0) as u64;
            format!(
                "{}% | {}h {:02}m | {} masques | soie {} | {} rosaires | {} éclats | zone {}/{}",
                p.completion,
                minutes / 60,
                minutes % 60,
                p.max_health,
                p.silk_max,
                p.rosaries,
                p.shell_shards,
                p.map_zone,
                p.extra_rest_zone
            )
        }
        Err(e) => format!("erreur : {e}"),
    }
}
