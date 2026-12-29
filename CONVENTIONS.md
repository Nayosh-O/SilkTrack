# Conventions

## Branches

| Branche | Rôle |
|---|---|
| `main` | version stable |
| `dev` | travail en cours |

On travaille sur `dev`, puis on ouvre une pull request vers `main` quand l'étape fonctionne.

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

## Tests

- Tests unitaires dans le fichier testé (`#[cfg(test)]`), lancés avec `cargo test`.
- Un test porte sur un seul comportement et son nom le décrit.

## À ne jamais versionner

- les sauvegardes (`*.dat` et leurs versions `.json`) ;
- l'image de la carte du jeu (elle appartient à Team Cherry) ;
- le dossier `target/`.
