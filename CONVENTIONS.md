# Conventions

## Branches

| Branche | Rôle |
|---|---|
| `main` | version stable |
| `dev` | intégration des parties testées |
| `type/nom-court` | une partie en cours de développement |

- Quand le travail se découpe en plusieurs parties, chaque partie a sa branche, créée depuis `dev`.
- Un petit changement isolé peut être fait directement sur `dev`.
- Nom : le type du commit, puis la partie, en minuscules avec des tirets (`feat/locate-save`, `fix/decode`).
- Une branche ne contient qu'une partie, pour repérer facilement d'où vient un bug.
- Avant de fusionner dans `dev` : le code compile, la partie est testée, `cargo fmt` et `cargo clippy` passent.
- La fusion se fait par pull request vers `dev`, puis la branche est supprimée.
- `dev` est fusionnée dans `main` par pull request quand l'ensemble fonctionne.

## Commits

Format : `type(portée): description`

| Type | Usage |
|---|---|
| `feat` | nouvelle fonctionnalité |
| `fix` | correction de bug |
| `docs` | documentation |
| `refactor` | réorganisation sans changement de comportement |
| `test` | ajout ou modification de tests |
| `chore` | configuration, dépendances |

- Portées : `save`, `data`, `ui`, `map`.
- Description en français, courte, sans point final.
- Un commit = un changement qui compile.

Exemple : `feat(save): décodage des sauvegardes .dat`

## Code

- Identifiants en anglais, commentaires en français.
- Avant chaque commit Rust : `cargo fmt` puis `cargo clippy`.
- La sauvegarde n'est jamais ouverte en écriture.
- Pas de clé de sauvegarde inventée : chaque clé utilisée est vérifiée sur une vraie sauvegarde.

## Données

- Un texte affiché s'écrit `"texte"` (français seul) ou `{"fr": "...", "en": "..."}`.
- Une langue absente veut dire « pas encore traduit » ; un texte qui finit par ` *` n'est pas vérifié.
- Un nom de zone s'écrit une seule fois, dans `data/places.json` ; les autres fichiers y renvoient par ce nom.
- Les textes de l'interface sont dans `data/ui.json`, toujours dans les deux langues.

## Tests

- Tests unitaires dans le fichier testé (`#[cfg(test)]`), lancés avec `cargo test`.
- Un test porte sur un seul comportement et son nom le décrit.

## À ne jamais versionner

- les sauvegardes (`*.dat` et leurs versions `.json`) ;
- l'image de la carte du jeu (elle appartient à Team Cherry) ;
- le dossier `target/`.
