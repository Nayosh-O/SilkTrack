# SilkTrack

Application PC (Windows / Steam) pour les joueurs de *Hollow Knight: Silksong* : elle lit la sauvegarde
du jeu pour montrer où on en est dans sa progression.

> ⚠️ Projet en cours de développement : le tableau de bord suit pour l'instant les Reelbugs, les boss, les
> ennemis, les outils, les quêtes, les améliorations et les puces perdues. Les autres catégories et la carte interactive sont à venir.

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
| Écran de sélection des 4 emplacements, avec choix du dossier | ✅ En place |
| Sélection ou glisser-déposer d'un fichier (`.dat` ou `.json`), d'un dossier | ✅ En place |
| Actualisation automatique quand le jeu sauvegarde, ou par bouton | ✅ En place |
| Progression globale (valeur du jeu) et par catégorie | ⏳ En cours (Reelbugs, boss, ennemis, outils, quêtes, améliorations, puces perdues) |
| Listes obtenu / manquant, filtres et recherche | ⏳ En cours (Reelbugs, boss, ennemis, outils, quêtes, améliorations, puces perdues) |
| Fiche détaillée des ennemis, des boss, des quêtes, des améliorations, des Reelbugs et des puces perdues | ✅ En place |
| Interface en français ou en anglais, avec l'avancement de chaque traduction | ⏳ En cours (interface traduite, données en français) |
| Carte interactive des éléments manquants et de leurs prérequis | ⏳ Prévu |

## Stack technique

- **Application :** Tauri 2 (`tauri-plugin-dialog` pour choisir un dossier)
- **Lecture de la sauvegarde :** Rust (`aes`, `base64`, `serde`, `serde_json`)
- **Surveillance du fichier :** `notify`
- **Interface :** HTML, CSS, JavaScript
- **Données du jeu :** fichiers JSON modifiables dans `data/`

## Structure du projet

```
.
├── .gitignore
├── README.md
├── CONVENTIONS.md
├── CLAUDE.md                # résumé du projet pour Claude Code
├── data
│   ├── bosses.json          # les 49 boss et leur détection
│   ├── enemies.json         # les 217 ennemis : victoires requises et zones
│   ├── boss_stats.json      # chiffres des fiches des boss
│   ├── enemy_stats.json     # chiffres des fiches des ennemis
│   ├── fleas.json           # les 30 puces perdues : zone, acte, prérequis, détection
│   ├── places.json          # noms des lieux, en français et en anglais
│   ├── quests.json          # les 85 quêtes : type, acte, zone, fiche, détection
│   ├── reelbugs.json        # les 60 Reelbugs : taille, difficulté, récompense, chances de pêche
│   ├── tools.json           # les 58 outils : couleur, lieu, détection
│   ├── upgrades.json        # les 79 améliorations en 7 sections : lieu, acte, détection
│   ├── ui.json              # textes de l'interface, en français et en anglais
│   └── zones.json           # lieu de chaque zone (clé : mapZone/extraRestZone)
├── src                      # interface
│   ├── index.html
│   ├── style.css
│   ├── i18n.js              # choix de la langue
│   ├── slots.js             # écran de sélection d'un emplacement
│   ├── dashboard.js         # tableau de bord de progression
│   ├── fleas.js             # vue des puces perdues : liste groupée, filtres, fiche
│   ├── quests.js            # vue des quêtes : liste groupée, filtres, fiche
│   ├── reelbugs.js          # vue des Reelbugs : liste, chances de pêche par leurre
│   └── upgrades.js          # vue des améliorations : grille des sections, liste, fiche
└── src-tauri
    ├── Cargo.toml
    ├── Cargo.lock
    ├── build.rs
    ├── tauri.conf.json
    ├── capabilities         # droits de la fenêtre
    ├── icons                # icône provisoire
    └── src
        ├── main.rs          # lance l'application
        ├── commands.rs      # fonctions appelées par l'interface
        ├── i18n.rs          # langues, traductions et leur avancement
        ├── zones.rs         # lieu de la sauvegarde
        ├── progress.rs      # catégories du tableau de bord
        └── save
            ├── mod.rs
            ├── decode.rs    # .dat vers JSON, ou .json déjà décodé
            ├── locate.rs    # trouve les dossiers et les emplacements
            ├── parse.rs     # informations de chaque emplacement
            └── watch.rs     # prévient quand le jeu sauvegarde (dossier ou fichier)
```

À venir : les autres listes du jeu dans `data/`, puis `map.js`.

## Prérequis

- Windows 10 ou 11
- [Git](https://git-scm.com/downloads) (avec Git Bash)
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), avec
  « Développement Desktop en C++ »
- [Rust](https://rustup.rs) avec la chaîne MSVC (`rustup default stable-msvc`)
- WebView2 (déjà présent sur Windows 11 et les Windows 10 récents), pour l'interface

Extensions VS Code conseillées : `rust-analyzer`, `Tauri`, `CodeLLDB`, `Even Better TOML`.

## Démarrage

```bash
git clone https://github.com/Nayosh-O/SilkTrack.git
cd SilkTrack/src-tauri
cargo run
```

La première compilation prend plusieurs minutes. La fenêtre affiche les 4 emplacements du dossier détecté ;
le bouton « Choisir un dossier » permet d'en prendre un autre. Choisir un emplacement ouvre son tableau de bord.

## Sources des données

- Noms internes et noms anglais des Reelbugs : [silksong-completionist](https://github.com/Br3zzly/silksong-completionist) (licence MIT), vérifiés sur [HollowSilk](https://hollowsilk.gg/silksong/reelbugs/)
- Détection des boss : silksong-completionist
- Noms et lieux des boss : [EtalonGame](https://etalongame.com/fr/hollow-knight-silksong-all-bosses/),
  [wiki français](https://fr.hollowknight.wiki/w/Boss_(Silksong))
- Noms internes et noms anglais des ennemis : silksong-completionist, [HollowSilk](https://hollowsilk.gg/silksong/enemies/) (DLC)
- Victoires requises par ennemi : [Game8](https://game8.co/games/Hollow-Knight-Silksong/archives/549751),
  [ShowGamer](https://showgamer.com/en/guides/9432-vse-novye-vragi-v-hollow-knight-silksong-sea-of-sorrow-gde-nayti) (DLC),
  [HollowSilk](https://hollowsilk.gg/silksong/enemies/)
- Noms français et zones des ennemis : [Millenium](https://www.millenium.org/guide/428140.html)
- Chiffres des fiches des ennemis : [HollowSilk](https://hollowsilk.gg/silksong/enemies/)
- Chiffres et récompenses des boss : [HollowSilk](https://hollowsilk.gg/silksong/bosses/)
- Noms et lieux anglais des boss : [HollowSilk](https://hollowsilk.gg/silksong/bosses/) (Craggler : page des ennemis), silksong-completionist
- Taille, difficulté, niveau de récompense et chances de pêche par bassin des Reelbugs :
  [HollowSilk](https://hollowsilk.gg/silksong/reelbugs/) (chances tirées des fichiers du jeu 1.1.33404) ; le leurre
  vient de la page (Lifeblood Lure) ou du bassin (un bassin de lave demande le Lava Lure). Noms français des
  bassins et conseils écrits pour SilkTrack ; la description et l'indice du jeu ne sont pas recopiés
- Noms internes, couleurs et noms anglais des outils : silksong-completionist
- Noms anglais et lieux des outils en anglais : [HollowSilk](https://hollowsilk.gg/silksong/tools/)
- Noms français et lieux des outils : [Millenium](https://www.millenium.org/guide/428177.html)
- Liste des quêtes, clés de sauvegarde et faits des fiches (donneur, zone, acte, récompense, prérequis) :
  [HollowSilk](https://hollowsilk.gg/silksong/quests/) ; objectifs écrits pour SilkTrack
- Liste des améliorations (aiguille, sacoche, kit, fragments, médaillons, compétences de soie), lieux et façon de
  les obtenir : silksong-completionist ; détection vérifiée sur une sauvegarde
- Noms français des améliorations, des compétences de soie et des prérequis : [wiki Hollow Knight](https://hollowknight.wiki/w/Skills_and_Abilities_(Silksong)),
  noms du jeu dans chaque langue (modèle Localisation)
- Noms français des Reelbugs et des leurres : [guide DailyGamer](https://dailygamer.com.br/fr/article/hollow-knight-silksong-sea-of-sorrow-fishing-linecaster-guide/)
- Noms anglais des lieux : guides DailyGamer publiés en français et en anglais ([pêche](https://dailygamer.com.br/en/article/hollow-knight-silksong-sea-of-sorrow-fishing-linecaster-guide/), [acte 3](https://dailygamer.com.br/en/article/hollow-knight-silksong-how-to-unlock-act-3/), [clés simples](https://dailygamer.com.br/en/article/hollow-knight-silksong-simple-keys-locations-doors/)), lieux des boss (Les Abysses, Tour Corallienne) ; coins de pêche de [HollowSilk](https://hollowsilk.gg/silksong/reelbugs/), comparés Reelbug par Reelbug ; zones des ennemis sur leurs fiches HollowSilk (Wraith, Drapefly, Drapemite, Giant Drapemite)
- Liste des puces perdues, drapeaux de sauvegarde et actes : `src/data/completion.json` de
  [silksong-save-lab](https://github.com/IKInecro/silksong-save-lab) (repris de silksong-completionist) ;
  associations contrôlées avec les marqueurs MapGenie de `src/data/map.json` (même dépôt)
- Lieux des puces et façon de les atteindre : [HollowSilk](https://hollowsilk.gg/silksong/fleas/) ; textes écrits
  pour SilkTrack, en français et en anglais
- Prérequis des puces, gardés quand deux sources sont d'accord : silksong-completionist, HollowSilk,
  [Fextralife](https://hollowknightsilksong.wiki.fextralife.com/Lost+Fleas),
  [GamingBolt](https://gamingbolt.com/hollow-knight-silksong-guide-all-30-lost-flea-locations)

## Sauvegardes

Les sauvegardes se trouvent dans
`%USERPROFILE%\AppData\LocalLow\Team Cherry\Hollow Knight Silksong\<ID Steam>\` (`user1.dat` à `user4.dat`,
un fichier par emplacement).

SilkTrack les ouvre **en lecture seule** et ne les modifie jamais.
