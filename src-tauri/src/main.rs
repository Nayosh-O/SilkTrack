// Programme provisoire pour vérifier decode.rs ; il sera remplacé par l'application Tauri.
mod save;

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage : cargo run -- <chemin vers user1.dat>");
        return ExitCode::FAILURE;
    };

    match save::decode::decode_file(&path) {
        Ok(json) => {
            let player = &json["playerData"];
            let deposited = player["ReelbugsDeposited"]["savedData"]
                .as_array()
                .map_or(0, Vec::len);
            println!("version du jeu    : {}", player["version"]);
            println!("complétion        : {}", player["completionPercentage"]);
            println!("reelbugs déposés  : {deposited}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("erreur : {e}");
            ExitCode::FAILURE
        }
    }
}
