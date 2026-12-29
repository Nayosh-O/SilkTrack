# SilkTrack

Application PC (Windows / Steam) pour les joueurs de *Hollow Knight: Silksong* : elle lit la sauvegarde
du jeu pour montrer où on en est dans sa progression.

> ⚠️ Projet en cours de développement : seules la détection et la lecture des sauvegardes sont écrites.

**Contenu :**

- [Fonctionnalités](#fonctionnalités)
- [Stack technique](#stack-technique)
- [Structure du projet](#structure-du-projet)
- [Prérequis](#prérequis)
- [Démarrage](#démarrage)
- [Sauvegardes](#sauvegardes)

Les règles du projet (branches, commits, code, tests) sont dans [CONVENTIONS.md](CONVENTIONS.md).

## Fonctionnalités

| Fonctionnalité | État |
|---|---|
| Décodage de la sauvegarde `.dat`, en lecture seule | ✅ En place |
| Détection automatique du dossier de sauvegarde | ✅ En place |
| Sélection ou glisser-déposer manuel d'un fichier | ⏳ Prévu |
| Actualisation automatique quand le jeu sauvegarde, ou par bouton | ⏳ Prévu |
| Progression globale (valeur du jeu) et par catégorie | ⏳ Prévu |
| Listes obtenu / manquant, filtres et recherche | ⏳ Prévu |
| Carte interactive des éléments manquants et de leurs prérequis | ⏳ Prévu |

## Stack technique

- **Application :** Tauri (pas encore intégré)
- **Lecture de la sauvegarde :** Rust (`aes`, `base64`, `serde_json`)
- **Surveillance du fichier :** `notify` (à venir)
- **Interface :** HTML, CSS, JavaScript (à venir)
- **Données du jeu :** fichiers JSON modifiables, construits depuis le wiki (à venir)

## Structure du projet

```
.
├── .gitignore
├── README.md
├── CONVENTIONS.md
└── src-tauri
    ├── Cargo.toml
    ├── Cargo.lock
    └── src
        ├── main.rs          # programme provisoire de vérification
        └── save
            ├── mod.rs
            ├── decode.rs    # .dat vers JSON
            ├── locate.rs    # trouve les dossiers et les emplacements
            └── parse.rs     # informations de chaque emplacement
```

À venir : `data/` (listes du jeu), `src/` (interface), puis `watch.rs`.

## Prérequis

- Windows 10 ou 11
- [Git](https://git-scm.com/downloads) (avec Git Bash)
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), avec
  « Développement Desktop en C++ »
- [Rust](https://rustup.rs) avec la chaîne MSVC (`rustup default stable-msvc`)
- WebView2 (déjà présent sur Windows 11 et les Windows 10 récents), pour la future interface

Extensions VS Code conseillées : `rust-analyzer`, `Tauri`, `CodeLLDB`, `Even Better TOML`.

## Démarrage

```bash
git clone https://github.com/Nayosh-O/SilkTrack.git
cd SilkTrack/src-tauri
cargo run
```

Le programme détecte les dossiers Steam et affiche les informations de chaque emplacement. Pour un autre
dossier : `cargo run -- "chemin/du/dossier"`. Les tests se lancent avec `cargo test`.

## Sauvegardes

Les sauvegardes se trouvent dans
`%USERPROFILE%\AppData\LocalLow\Team Cherry\Hollow Knight Silksong\<ID Steam>\` (`user1.dat` à `user4.dat`,
un fichier par emplacement).

SilkTrack les ouvre **en lecture seule** et ne les modifie jamais.
