//! Surveillance des sauvegardes affichées (un dossier ou un fichier), en lecture seule.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

use super::locate::SLOT_COUNT;

/// Le jeu écrit en plusieurs fois : on attend ce temps sans changement avant de prévenir.
const QUIET: Duration = Duration::from_millis(500);

/// Appelle `on_change` quand une sauvegarde change : `user1.dat` à `user4.dat` si `path` est un dossier,
/// ou ce fichier seul. La surveillance s'arrête quand la valeur renvoyée est détruite.
pub fn watch(
    path: &Path,
    on_change: impl Fn() + Send + 'static,
) -> notify::Result<RecommendedWatcher> {
    // Pour un fichier, on surveille son dossier : le jeu peut remplacer le fichier au lieu de l'écrire.
    let (folder, file) = match (path.is_file(), path.parent(), path.file_name()) {
        (true, Some(parent), Some(name)) => (parent, Some(name.to_os_string())),
        _ => (path, None),
    };
    let (sender, receiver) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        if event.is_ok_and(|e| concerns_save(&e, file.as_deref())) {
            let _ = sender.send(());
        }
    })?;
    watcher.watch(folder, RecursiveMode::NonRecursive)?;

    thread::spawn(move || {
        while receiver.recv().is_ok() {
            while receiver.recv_timeout(QUIET).is_ok() {}
            on_change();
        }
    });
    Ok(watcher)
}

/// `file` : le seul fichier suivi ; sans lui, les emplacements `user1.dat` à `user4.dat`.
fn concerns_save(event: &Event, file: Option<&OsStr>) -> bool {
    // Nos propres lectures produisent des événements d'accès : il faut les ignorer.
    !event.kind.is_access()
        && event.paths.iter().any(|p| {
            p.file_name().is_some_and(|name| match file {
                Some(file) => name == file,
                None => is_slot_name(name),
            })
        })
}

fn is_slot_name(name: &OsStr) -> bool {
    (1..=SLOT_COUNT).any(|i| name == OsStr::new(&format!("user{i}.dat")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("silktrack-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn reports_a_written_save_once() {
        let path = folder("watch-save");
        let (sender, receiver) = mpsc::channel();
        let watcher = watch(&path, move || sender.send(()).unwrap()).unwrap();

        fs::write(path.join("user1.dat"), "a").unwrap();
        fs::write(path.join("user1.dat"), "ab").unwrap();

        assert!(receiver.recv_timeout(Duration::from_secs(5)).is_ok());
        assert!(receiver.recv_timeout(QUIET * 3).is_err());
        drop(watcher);
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn follows_only_the_chosen_file() {
        let path = folder("watch-file");
        let chosen = path.join("old.dat");
        fs::write(&chosen, "a").unwrap();
        thread::sleep(QUIET);
        let (sender, receiver) = mpsc::channel();
        let watcher = watch(&chosen, move || sender.send(()).unwrap()).unwrap();

        fs::write(path.join("user1.dat"), "a").unwrap();
        assert!(receiver.recv_timeout(QUIET * 3).is_err());
        fs::write(&chosen, "ab").unwrap();
        assert!(receiver.recv_timeout(Duration::from_secs(5)).is_ok());
        drop(watcher);
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn ignores_reads_and_other_files() {
        let path = folder("watch-other");
        fs::write(path.join("user1.dat"), "a").unwrap();
        // Laisse passer les événements de la création.
        thread::sleep(QUIET);
        let (sender, receiver) = mpsc::channel();
        let watcher = watch(&path, move || sender.send(()).unwrap()).unwrap();

        fs::read(path.join("user1.dat")).unwrap();
        fs::write(path.join("user1.dat.bak1"), "a").unwrap();

        assert!(receiver.recv_timeout(QUIET * 3).is_err());
        drop(watcher);
        fs::remove_dir_all(path).unwrap();
    }
}
