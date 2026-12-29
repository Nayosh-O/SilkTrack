//! Surveillance du dossier de sauvegardes affiché, en lecture seule.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

use super::locate::SLOT_COUNT;

/// Le jeu écrit en plusieurs fois : on attend ce temps sans changement avant de prévenir.
const QUIET: Duration = Duration::from_millis(500);

/// Appelle `on_change` quand un `user1.dat` à `user4.dat` de `folder` change.
/// La surveillance s'arrête quand la valeur renvoyée est détruite.
pub fn watch(
    folder: &Path,
    on_change: impl Fn() + Send + 'static,
) -> notify::Result<RecommendedWatcher> {
    let (sender, receiver) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        if event.is_ok_and(|e| concerns_save(&e)) {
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

fn concerns_save(event: &Event) -> bool {
    // Nos propres lectures produisent des événements d'accès : il faut les ignorer.
    !event.kind.is_access()
        && event
            .paths
            .iter()
            .any(|p| p.file_name().is_some_and(is_slot_name))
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
