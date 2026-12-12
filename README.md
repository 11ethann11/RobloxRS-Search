# Roblox Lookup (Rust)

Application de **bureau** en Rust : on saisit un pseudo ou un ID Roblox et
l'application affiche toutes les informations publiques du joueur.

Pas de terminal, pas de serveur web, pas de JavaScript : une fenêtre native
construite avec [`eframe`/`egui`](https://github.com/emilk/egui).

```bash
cargo run --release
```

## Ce que l'application affiche

- **Profil** : avatar, nom affiché, pseudo, ID, date de création + ancienneté,
  description, badge vérifié, statut banni, lien vers le profil Roblox.
- **Statistiques** : amis, followers, suivis, visibilité de l'inventaire.
- **Inventaire complet** : 35 catégories (chapeaux, cheveux, vêtements 2D et 3D,
  chaussures, têtes dynamiques, anims, émotes, décals…), page suivante
  (« Charger plus »), tri (récents / anciens / nom / prix-RAP).
- **Fiche détaillée de chaque objet** au clic : description, créateur
  (utilisateur ou groupe, avec vérification), prix, statut **Limited /
  Limited Unique**, quantité totale, ventes, RAP, date d'obtention et de
  parution, lien catalogue, miniature.
- **Objets Limited** avec RAP total, **avatar actuel** (accessoires + émotes),
  **amis**, **groupes**, **jeux créés et favoris**, **anciens pseudos**.

## Badges : deux cartes, deux réalités

| Carte | Source | Pourquoi |
| --- | --- | --- |
| **Badges Roblox officiels** | inventaire `FrontAccessory` (épingles) | L'endpoint `accountinformation.roblox.com/v1/users/{id}/roblox-badges` renvoie **404** : Roblox a retiré les badges système des profils le 10/02/2026. Chaque badge (Veteran, Friendship, Homestead, Bricksmith…) a été converti en épingle d'avatar offerte à ses détenteurs, donc on les reconstruit depuis l'inventaire. |
| **Derniers badges de jeux** | `badges.roblox.com/v1/users/{id}/badges` | Renvoie **403 « Invalid authentication data provided »** : cet endpoint exige désormais une authentification. L'application l'affiche comme « accès bloqué par Roblox », et non comme « badges privés ». |

## Architecture

| Fichier | Rôle |
| --- | --- |
| `src/main.rs` | lance la fenêtre native (eframe). |
| `src/api.rs` | appels HTTP vers les API publiques Roblox, extraction tolérante du JSON, modèles (`Profile`, `Item`, `Group`…), reconstruction des badges. |
| `src/app.rs` | interface egui : cartes, onglets d'inventaire, fiche objet, thème sombre. |
| `src/workers.rs` | threads de fond (profil, inventaire, miniatures) : l'interface ne bloque jamais. |

Aucune authentification n'est utilisée : seules les données publiques sont
accessibles, et les sections privées sont signalées comme telles.

## Compilation

Prérequis : une toolchain Rust récente (édition 2021) et, sous Linux, les
paquets de développement graphique habituels (`libxkbcommon`, `libwayland` ou
`libx11`, pilotes OpenGL/Vulkan). Sur Windows et macOS, `cargo run --release`
suffit.

```bash
cargo build --release   # binaire dans target/release/roblox-lookup
cargo run --release
```
