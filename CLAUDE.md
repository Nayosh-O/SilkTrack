# SilkTrack

Application PC (Windows / Steam) qui lit la sauvegarde de *Hollow Knight: Silksong*, en lecture seule,
et montre la progression du joueur. Dépôt public : `Nayosh-O/SilkTrack`.

État au 31 décembre 2026. Détails dans `README.md`, règles complètes dans `CONVENTIONS.md`.

## Règles de travail

- Toujours répondre en français, même quand le code, les commandes ou les sources sont en anglais.
- Ne rien ajouter qui n'a pas été demandé : proposer d'abord, attendre l'accord.
- Avancer étape par étape. S'il manque une information, la demander.
- Ne jamais ouvrir une sauvegarde en écriture.
- Ne jamais inventer une clé de sauvegarde : la vérifier sur une vraie sauvegarde.
- Un texte s'écrit `"texte"` (français seul) ou `{"fr": "...", "en": "..."}`. Une langue absente n'est pas
  traduite ; un texte pas vérifié finit par ` *` (`Hook Hermit *`).
- Une donnée sans source fiable reste absente du JSON : l'interface affiche « Inconnu ».
- Ne jamais versionner les sauvegardes, l'image de la carte ou les sprites du jeu.

## Technologies

- **Application :** Tauri 2, `tauri-plugin-dialog`
- **Backend :** Rust 2021 (`aes`, `base64`, `serde`, `serde_json`, `notify`)
- **Interface :** HTML, CSS et JavaScript sans framework ni étape de build
- **Données :** JSON dans `data/`, inclus à la compilation (`include_str!`)

## Architecture

```
data/                   données du jeu
  bosses.json           49 boss : nom, lieu, règles de détection
  boss_stats.json       fiches des boss (clé : nom français du boss)
  enemies.json          217 ennemis : id interne, victoires requises, zones, DLC
  enemy_stats.json      fiches des ennemis (clé : id interne)
  fleas.json            30 puces perdues : drapeau, acte, zone, comment l'obtenir, prérequis
  places.json           noms des lieux, dans chaque langue
  quests.json           85 quêtes : règles de détection, type, acte, zone, fiche (anglais seulement)
  reelbugs.json         60 Reelbugs : taille, difficulté, récompense, conseil, chances par bassin et leurre
  tools.json            58 outils : identifiants internes, couleur, lieu, DLC
  ui.json               textes de l'interface, dans chaque langue
  upgrades.json         79 améliorations en 7 sections : règles, acte, zone, source, comment l'obtenir
  zones.json            lieu de la sauvegarde (clé : mapZone/extraRestZone, valeur : nom de places.json)
src/                    interface
  i18n.js               liste des langues, textes de l'interface (t)
  slots.js              écran des 4 emplacements
  dashboard.js          catégories, filtres, recherche, fiches
  fleas.js              puces perdues : liste groupée par acte ou zone, filtres, fiche à droite
  quests.js             quêtes : liste groupée par acte ou zone, filtres, fiche à droite
  reelbugs.js           Reelbugs : liste à gauche, fiche à droite (chances de pêche groupées par leurre)
  upgrades.js           améliorations : grille des sections, puis liste et fiche à droite
src-tauri/src/
  commands.rs           commandes appelées par l'interface
  i18n.rs               langues, textes {fr, en}, lieux, pourcentage de traduction
  progress.rs           construit les catégories à partir de data/ et de la sauvegarde
  zones.rs              lieu de la sauvegarde, d'après zones.json
  save/decode.rs        .dat vers JSON, ou .json déjà décodé (BOM accepté)
  save/locate.rs        trouve les dossiers et les emplacements
  save/parse.rs         lit les valeurs (profil, drapeaux, nombres, objets des salles, victoires, quêtes)
  save/watch.rs         surveille le dossier, ou le fichier choisi
```

- **Flux :** `.dat` ou `.json` → `decode` → `parse` → `progress` → commande `read_progress` → `dashboard.js`.
- **Commandes :** `detect_folders`, `read_path` (dossier ou fichier), `watch_path`, `read_progress`, `ui_texts`, `languages`,
  `quit`. Toutes celles qui renvoient du texte reçoivent la langue (`lang` : `fr` ou `en`).
- **Langues :** un texte manquant s'affiche dans l'autre langue avec ` *`. Le pourcentage de chaque langue
  compte les textes distincts traduits et vérifiés (les textes sans lettre ne comptent pas) ; il est caché à
  100 %. Anglais par défaut ; la langue choisie est gardée dans `localStorage`.
- **Actualisation :** `watch.rs` détecte une sauvegarde, l'événement `save-changed` relance la lecture.
- **Fichier choisi :** bouton « Choisir un fichier » ou glisser-déposer sur l'écran des emplacements ; un
  fichier s'affiche seul sur une carte, un dossier déposé comme « Choisir un dossier ».
- **Ennemis et boss :** détectés par les compteurs de `playerData.EnemyJournalKillData.list`. Les Grandes
  Volucornes et la Volucorne en Furie partagent un compteur, elles utilisent donc un drapeau.
- **Reelbugs :** obtenu = pêché, même non déposé. Leurre : `linecaster`, `lava` ou `lifeblood`, noms dans
  `ui.json` (`lure.*`). Ne pas recopier la description ni l'indice du jeu : un conseil (`tip`) écrit pour
  SilkTrack, en français et en anglais, seulement s'il apporte une information que la fiche ne donne pas.
- **Outils :** obtenu = `IsUnlocked` dans `playerData.Tools`, même caché (`IsHidden`). Une amélioration
  (`upgrade`) change le nom affiché. Les outils `"counted": false` ne comptent pas dans les 100 %.
- **Quêtes :** terminée = `IsCompleted` dans `playerData.QuestCompletionData`, ou un drapeau (mélodies,
  cœurs), ou une victoire (Last Dive : Lost Lace, car la quête reste non terminée après la fin du jeu).
- **Améliorations :** obtenue = un nombre atteint (`{"min":["nailUpgrades",1]}`), un objet de salle pris
  (`{"scene":["Crawl_02","Heart Piece"]}`, dans `sceneData.persistentBools`), un drapeau, une quête ou un outil
  débloqué (`{"tool":"Silk Spear"}`, dans `playerData.Tools`). Sections : aiguille, sacoche, kit, fragments de
  masque, fragments de bobine, médaillons de souvenir, compétences de soie.
- **Puces perdues :** trouvée = drapeau de `playerData` vrai : 27 `SavedFlea_<salle>`, `tamedGiantFlea`
  (puce géante), `CaravanLechReturnedToCaravan` (Kratt), `MetTroupeHunterWild` (Vog). Un prérequis n'est
  affiché que si deux sources le confirment ; une alternative s'écrit dans un seul texte (« Pas rapide ou
  Cape flottante »).
- **Renommer un boss :** changer son nom dans `bosses.json` et dans `boss_stats.json` (clé : nom français).

## Commandes

Depuis `src-tauri/` :

```bash
cargo run
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
```

## Git

- `main` : version stable. `dev` : intégration. Une branche `type/nom-court` par partie, créée depuis `dev`.
- Commits : `type(portée): description` en français, portées `save`, `data`, `ui`, `map`.
- Pull request vers `dev`, avec un merge commit, puis suppression de la branche.
- Lancer `git add` depuis la racine et vérifier `git status` : des copies de fichiers ont déjà été
  commit par erreur dans `src-tauri/`.

## Terminé (fusionné dans `dev`)

- Décodage de la sauvegarde et détection du dossier, avec choix manuel du dossier
- Écran des 4 emplacements, bouton « Quitter »
- Choix ou glisser-déposer d'un fichier `.dat` ou `.json`, surveillé comme un dossier
- Actualisation automatique et par bouton
- Tableau de bord : pourcentage du jeu, total par catégorie, filtres, recherche
- Catégories Reelbugs, Boss et Ennemis (découvert / complété, filtres par zone et DLC)
- Fiche au clic pour les ennemis et les boss
- Catégorie Outils : couleurs, nom amélioré, outils hors 100 %, filtres couleur et DLC
- Catégorie Quêtes : 85 quêtes (HollowSilk), groupées par acte ou zone, filtres, fiche à droite
- Catégorie Améliorations : 79 éléments en 7 sections (silksong-completionist), grille puis liste et fiche
- Fiche des Reelbugs : taille, difficulté, récompense, chances de pêche par bassin et leurre (HollowSilk)
- Compétences de soie dans la grille des améliorations, noms français officiels (wiki Hollow Knight)
- Catégorie Puces perdues : 30 puces (silksong-save-lab), groupées par acte ou zone, fiche à droite

## Problèmes connus

Aucun bug bloquant connu. Limites actuelles des données :

- 6 ennemis sans chiffres : Feu Follet, Bouefrasse, Fouisseur des Sables, Tentacules du Néant,
  Spore Salin, Flinnskipper.
- 4 ennemis sans zone : Tentacules du Néant, Masse du Néant, Ombrelisse, Flinnskipper.
- Noms français à trouver : 20 ennemis du DLC, des objets (butins, récompenses) et 5 lieux (Blueblood Armada,
  Chapel of the Seafarer, Citadel Spa, Exhaust Organ, Hatchery Rock).
- Lieux sans nom anglais (2) : Surface et Village sans nom, zones du Skrill d'après Millenium (des descriptions,
  pas des noms de zone ; HollowSilk ne donne pas de lieu).
- PV en version filée noire souvent inconnus.
- Plasmidia : coups pour tuer et victoires requises inconnus.
- Capitaine Sang-Bleu : récompense du second combat inconnue.
- Le second combat contre Lace n'est pas une entrée séparée.
- Salvation Invoquée n'existe qu'en mode Âme d'acier : « Manquant » sur une partie normale.
- Quêtes : clés jamais vues dans une sauvegarde : `Bay Donation 2`, `Huntress Quest Runt`,
  `Courier Delivery Songclave`, `Courier Delivery Fleatopia`, `Courier Delivery Fixer`, `Steel Sentinel Pt2`.
- Quêtes : clés déduites (absentes de la table de HollowSilk) : Silk and Soul (`Soul Snare`), Strength of
  the Sea (`Bay Crest Pt3`), Sea of Sorrow (`Bay Final Treasure Final`), The Forgotten Sea (`Courier Bay Access`).
- Quêtes : Broodfeast et Runtfeast s'excluent et A Vassal Lost n'existe qu'en Âme d'acier : 85 / 85 est
  impossible. Textes des quêtes en anglais seulement ; Rebuilding the Bay n'a pas de fiche.
- Outils : clés jamais vues dans une sauvegarde : `Brolly Spike`, `Quick Sling`, `Deep Pearl`,
  `Curve Claws Upgraded`, `Mosscreep Tool 2`, `WebShot Forge`, `WebShot Architect`, `Shell Satchel`.
- Outils : 8 sans nom ni lieu en français (les 5 du DLC, Longclaw, Needle Phial, Snare Setter) ; lieu
  de Courbefaux seulement en anglais. Noms et lieux anglais complets (HollowSilk).
- Améliorations : textes « comment l'obtenir » en anglais seulement. Noms français composés d'un nom officiel et
  d'un numéro ou d'un lieu (« Sac à outils #1 », « Médaillon de Souvenir · Clochelle »). Lieu sans nom
  français : Grand Gate.
- Puces perdues : « Puce perdue » pas vérifié en français (wiki inaccessible), d'où les noms en ` *` ; Clé
  simple, Clé de l'Indolent et Clé de l'Hérétique aussi. Lieux sans nom français : Exhaust Organ, Citadel Spa.
- Puces perdues : prérequis cités par une seule source, donc pas affichés : Cape flottante (Far Fields),
  Cape de plumes (Greymoor #2, Blasted Steps, Mount Fay, Whispering Vaults #2, puce géante), Prise ferme
  (Sinner's Road, Deep Docks #2, Bilewater #2, Choral Chambers, Sands of Karak, Whispering Vaults #2),
  Clé de l'Indolent (The Slab). Puce géante : la Cape de plumes est requise pour silksong-completionist et
  seulement utile pour Fextralife. The Slab : le raccourci de la grotte ne vient que de MapGenie.
- Puces perdues : zones discutées. `SavedFlea_Library_09` : Whispering Vaults (HollowSilk), Songclave
  (silksong-completionist), Choral Chambers (MapGenie). `SavedFlea_Dust_09` : dans l'Exhaust Organ, mais
  région Bilewater pour MapGenie et devant l'entrée pour HollowSilk. Les trois sources de textes ne donnent
  pas de clé : les puces y sont associées par leur description, contrôlée par les marqueurs MapGenie.
- L'icône de l'application est provisoire.

## Prochaines étapes

1. Carte interactive des éléments manquants et de leurs prérequis, sur la vraie carte du jeu
2. Images dans les fiches (reportées, jamais dans le dépôt public)
3. Fusion de `dev` dans `main` quand l'ensemble fonctionne
4. Refonte du design à la fin, dans le style du jeu
