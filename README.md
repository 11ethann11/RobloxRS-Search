# RobloxRS-Search

## Roblox Lookup

Recherche d'un joueur Roblox par pseudo ou ID, avec toutes les infos publiques.

```bash
npm install
npm run dev      # http://localhost:3000
npm run build
```

### Mode « fixtures » (tests hors-ligne)

Quand l'accès à `roblox.com` n'est pas disponible (sandbox, CI), l'app peut servir
les réponses Roblox depuis `fixtures/roblox.json` :

```bash
ROBLOX_FIXTURES=1 npm run dev
```

Le fichier contient les données réelles du compte de test **EThaNN14460**
(`1722446214`) : profil, avatar, groupes, épingles de badges et détails d'objets.
`ROBLOX_FIXTURES_FILE=chemin.json` permet d'utiliser un autre jeu de données.

### Badges : pourquoi deux cartes différentes

| Carte | Source | État réel de l'API |
| --- | --- | --- |
| Badges Roblox officiels | inventaire `FrontAccessory` (épingles) | `accountinformation.roblox.com/v1/users/{id}/roblox-badges` renvoie **404** depuis le retrait des badges système des profils (10/02/2026). Chaque badge a été converti en épingle d'avatar offerte aux détenteurs : on les reconstruit depuis l'inventaire. |
| Derniers badges de jeux | `badges.roblox.com/v1/users/{id}/badges` | Renvoie **403 « Invalid authentication data provided »** : cet endpoint exige désormais une authentification. L'app l'affiche comme « accès bloqué par Roblox », pas comme « badges privés ». |

### Objets d'inventaire

Chaque objet est enrichi via `economy.roblox.com/v2/assets/{id}/details`
(description, créateur, prix, statut Limited, quantité) et
`economy.roblox.com/v1/assets/{id}/resale-data` (RAP) pour les objets limités.
Un clic sur un objet ouvre sa fiche détaillée ; un sélecteur permet de trier par
date, nom ou prix/RAP.

Routes API ajoutées : `GET /api/roblox/assets?ids=…` et `GET /api/roblox/thumbnail?badge=…|asset=…`.
