# roblox-lookup (Rust)

Recherche un joueur Roblox par **pseudo** ou **ID** et affiche toutes les infos publiques
(profil, amis, groupes, badges, avatar, jeux, inventaire complet…). Les sections privées sont signalées par [PRIVE].

```bash
cargo run --release -- Roblox      # par pseudo
cargo run --release -- 1           # par ID
cargo run --release                # mode interactif
```

## Mettre sur GitHub

```bash
git init && git add . && git commit -m "Roblox lookup en Rust"
gh repo create roblox-lookup --public --source=. --push
# ou dans ton repo existant :
git remote add origin https://github.com/<ton-user>/CL.git && git push -u origin main
```
