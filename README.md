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

## Badges

- **Badges Roblox officiels** : l'API des badges système renvoie 404 depuis le
  retrait des badges de profil (10/02/2026). Aucune mention de cette erreur
  n'est affichée : les badges sont reconstruits depuis les **épingles d'avatar**
  offertes aux détenteurs (inventaire `FrontAccessory`), et la carte n'existe
  que si des épingles sont trouvées.
- **Badges de jeux** : cet endpoint exige désormais une authentification (403),
  la carte a donc été **supprimée**.

## Interface

Direction « Aurora » : fond nuit bleu-violet, cartes vitrées très arrondies,
accents violet → cyan → rose, onglets d'inventaire en pastilles, bandeau
dégradé derrière l'avatar, tuiles de statistiques colorées et fenêtre de fiche
objet assortie. La grille d'inventaire s'adapte à la largeur de la fenêtre.

## Principe : rien d'inutile à l'écran

Tout ce qui n'est pas disponible (privé, refusé par Roblox, absent) n'est
simplement **pas affiché** : pas de carte vide, pas d'encart d'erreur, pas de
colonne fantôme. Les cartes sont placées en deux colonnes et une carte seule
occupe toute la largeur. Les onglets d'inventaire sans donnée accessible
disparaissent de la barre, une statistique inconnue ne s'affiche pas.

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
