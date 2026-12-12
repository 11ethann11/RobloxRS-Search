//! Couche « API Roblox ».
//!
//! Toutes les routes utilisées sont publiques et ne demandent aucune
//! authentification. Les réponses sont lues en `serde_json::Value` avec des
//! extracteurs tolérants : Roblox fait évoluer ses schémas, on ne casse pas
//! l'application si un champ disparaît.

#![allow(dead_code)]

use std::io::Read;
use std::time::Duration;

use chrono::{DateTime, FixedOffset};
use reqwest::blocking::Client;
use serde_json::{json, Value};

const USER_AGENT: &str = "Mozilla/5.0 (compatible; RobloxLookup/1.0)";

/// Résultat d'un appel HTTP.
pub enum Fetch {
    Ok(Value),
    /// 403 « classique » : la ressource est privée (inventaire masqué…).
    Private,
    /// 403 « authentification requise » : Roblox bloque l'accès publiquement.
    Blocked,
    Err(String),
}

pub fn client() -> Client {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(12))
        .build()
        .expect("client HTTP")
}

fn send(req: reqwest::blocking::RequestBuilder) -> Fetch {
    let mut tries = 0;
    loop {
        let response = match req.try_clone() {
            Some(r) => r.send(),
            None => return Fetch::Err("requête non rejouable".into()),
        };
        match response {
            Ok(res) => {
                let code = res.status().as_u16();
                if code == 429 && tries < 3 {
                    tries += 1;
                    std::thread::sleep(Duration::from_secs(4));
                    continue;
                }
                if code == 403 {
                    return Fetch::Private;
                }
                if !res.status().is_success() {
                    return Fetch::Err(format!("HTTP {code}"));
                }
                return match res.json::<Value>() {
                    Ok(v) => Fetch::Ok(v),
                    Err(e) => Fetch::Err(format!("réponse illisible : {e}")),
                };
            }
            Err(e) => return Fetch::Err(format!("réseau : {e}")),
        }
    }
}

pub fn get_value(client: &Client, url: &str) -> Fetch {
    send(client.get(url))
}

/// GET dont le 403 signifie « maintenant réservé aux comptes connectés »
/// (cas des badges de jeux) et non « privé ».
pub fn get_auth_blocked(client: &Client, url: &str) -> Fetch {
    match send(client.get(url)) {
        Fetch::Private => Fetch::Blocked,
        other => other,
    }
}

/* ------------------------------ extracteurs ------------------------------ */

fn field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key).filter(|x| !x.is_null())
}

pub fn s(v: &Value, key: &str) -> String {
    field(v, key)
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string()
}

pub fn opt_s(v: &Value, key: &str) -> Option<String> {
    field(v, key).and_then(|x| x.as_str()).map(str::to_string)
}

pub fn u(v: &Value, key: &str) -> Option<u64> {
    field(v, key).and_then(|x| x.as_u64())
}

pub fn b(v: &Value, key: &str) -> bool {
    field(v, key).and_then(|x| x.as_bool()).unwrap_or(false)
}

pub fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    field(v, key)
        .and_then(|x| x.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

/// Date RFC 3339 → « 27/06/2020 ».
pub fn fmt_date(raw: &str) -> String {
    match DateTime::parse_from_rfc3339(raw) {
        Ok(d) => d.format("%d/%m/%Y").to_string(),
        Err(_) => raw.to_string(),
    }
}

/// Ancienneté du compte en jours.
pub fn days_since(raw: &str) -> Option<i64> {
    let d: DateTime<FixedOffset> = DateTime::parse_from_rfc3339(raw).ok()?;
    Some((chrono::Utc::now() - d.with_timezone(&chrono::Utc)).num_days())
}

/* -------------------------------- modèles -------------------------------- */

#[derive(Clone, Default)]
pub struct Group {
    pub id: u64,
    pub name: String,
    pub members: u64,
    pub role: String,
    pub verified: bool,
}

#[derive(Clone, Default)]
pub struct Game {
    pub id: u64,
    pub place_id: Option<u64>,
    pub name: String,
    pub visits: Option<u64>,
}

#[derive(Clone, Default)]
pub struct Friend {
    pub id: u64,
    pub name: String,
    pub display_name: String,
}

/// Épingle de badge système trouvée dans l'inventaire.
#[derive(Clone, Default)]
pub struct SystemBadge {
    pub badge: String,
    pub item_name: String,
    pub asset_id: u64,
    pub granted: Option<String>,
}

#[derive(Clone, Default)]
pub struct GameBadge {
    pub id: u64,
    pub name: String,
    pub game: Option<String>,
    pub place_id: Option<u64>,
}

/// Objet d'inventaire (ou objet porté par l'avatar).
#[derive(Clone, Default)]
pub struct Item {
    pub asset_id: u64,
    pub name: String,
    pub asset_type: String,
    /// Date d'ajout à l'inventaire du joueur.
    pub acquired: Option<String>,
    /// Date de parution de l'objet.
    pub created: Option<String>,
    pub description: Option<String>,
    pub creator: Option<String>,
    pub creator_kind: Option<String>,
    pub creator_verified: bool,
    pub price: Option<u64>,
    pub for_sale: bool,
    pub limited: bool,
    pub limited_unique: bool,
    pub total_quantity: Option<u64>,
    pub sales: Option<u64>,
    pub rap: Option<u64>,
    pub serial: Option<u64>,
    pub image: Option<String>,
    /// `true` quand la fiche détaillée a été chargée.
    pub detailed: bool,
}

#[derive(Clone, Default)]
pub struct Profile {
    pub id: u64,
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub created: String,
    pub banned: bool,
    pub verified: bool,
    pub image_bust: Option<String>,
    pub image_full: Option<String>,
    pub friends: Option<u64>,
    pub followers: Option<u64>,
    pub followings: Option<u64>,
    pub can_view_inventory: Option<bool>,
    pub groups: Vec<Group>,
    pub friends_list: Vec<Friend>,
    pub friend_images: Vec<Option<String>>,
    pub games: Vec<Game>,
    pub favorites: Vec<Game>,
    pub username_history: Vec<String>,
    pub system_badges: Vec<SystemBadge>,
    pub system_badges_state: State,
    pub game_badges: Vec<GameBadge>,
    pub game_badges_state: State,
    pub avatar_type: String,
    pub avatar_assets: Vec<Item>,
    pub emotes: Vec<String>,
    pub limited: Vec<Item>,
    pub total_rap: u64,
}

/// État d'une sous-section (comme les `Section` de la version web).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Ok,
    Private,
    Blocked,
}

impl State {
    fn from_fetch(f: &Fetch) -> State {
        match f {
            Fetch::Private => State::Private,
            Fetch::Blocked => State::Blocked,
            _ => State::Ok,
        }
    }
}

/* ------------------------------ résolution ------------------------------- */

pub fn resolve_user(client: &Client, query: &str) -> Result<u64, String> {
    let q = query.trim().trim_start_matches('@');
    if q.is_empty() {
        return Err("Entre un pseudo ou un ID.".into());
    }

    if q.chars().all(|c| c.is_ascii_digit()) {
        match get_value(client, &format!("https://users.roblox.com/v1/users/{q}")) {
            Fetch::Ok(v) => return Ok(u(&v, "id").unwrap_or_else(|| q.parse().unwrap_or(0))),
            Fetch::Err(e) => return Err(format!("ID {q} : {e}")),
            _ => {}
        }
    }

    let res = send(client.post("https://users.roblox.com/v1/usernames/users").json(&json!({
        "usernames": [q],
        "excludeBannedUsers": false
    })));
    return match res {
        Fetch::Ok(v) => match arr(&v, "data").first() {
            Some(first) => u(first, "id").ok_or_else(|| "Joueur introuvable.".to_string()),
            None => Err("Joueur introuvable.".into()),
        },
        Fetch::Err(e) => Err(e),
        _ => Err("Joueur introuvable.".into()),
    };
}

/* ------------------------------ miniatures ------------------------------- */

/// Télécharge une image (miniature Roblox) et renvoie ses pixels RGBA.
pub fn download_image(client: &Client, url: &str) -> Result<(Vec<u8>, [usize; 2]), String> {
    let res = client
        .get(url)
        .send()
        .map_err(|e| format!("image : {e}"))?;
    if !res.status().is_success() {
        return Err(format!("image : HTTP {}", res.status().as_u16()));
    }
    let mut bytes = Vec::new();
    res.take(8 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("image : {e}"))?;
    let img = image::load_from_memory(&bytes).map_err(|e| format!("image : {e}"))?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok((rgba.into_raw(), [w as usize, h as usize]))
}

fn thumb_user(client: &Client, id: u64, kind: &str) -> Option<String> {
    let url = format!(
        "https://thumbnails.roblox.com/v1/users/{kind}?userIds={id}&size=420x420&format=Png&isCircular=false"
    );
    match get_value(client, &url) {
        Fetch::Ok(v) => arr(&v, "data").first().and_then(|x| opt_s(x, "imageUrl")),
        _ => None,
    }
}

fn thumbs_assets(client: &Client, ids: &[u64]) -> Vec<Option<String>> {
    if ids.is_empty() {
        return Vec::new();
    }
    let list: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    let url = format!(
        "https://thumbnails.roblox.com/v1/assets?assetIds={}&size=150x150&format=Png",
        list.join(",")
    );
    let mut out: Vec<Option<String>> = vec![None; ids.len()];
    if let Fetch::Ok(v) = get_value(client, &url) {
        for entry in arr(&v, "data") {
            if let (Some(target), Some(img)) = (u(entry, "targetId"), opt_s(entry, "imageUrl")) {
                if let Some(pos) = ids.iter().position(|id| *id == target) {
                    out[pos] = Some(img);
                }
            }
        }
    }
    out
}

fn thumbs_users(client: &Client, ids: &[u64]) -> Vec<Option<String>> {
    if ids.is_empty() {
        return Vec::new();
    }
    let list: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    let url = format!(
        "https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds={}&size=150x150&format=Png",
        list.join(",")
    );
    let mut out: Vec<Option<String>> = vec![None; ids.len()];
    if let Fetch::Ok(v) = get_value(client, &url) {
        for entry in arr(&v, "data") {
            if let (Some(target), Some(img)) = (u(entry, "targetId"), opt_s(entry, "imageUrl")) {
                if let Some(pos) = ids.iter().position(|id| *id == target) {
                    out[pos] = Some(img);
                }
            }
        }
    }
    out
}

/* --------------------------------- badges -------------------------------- */

/// Depuis 2026, les badges système Roblox n'existent plus comme badges de profil :
/// ils ont été convertis en épingles d'avatar (ajoutées à l'inventaire des
/// détenteurs). On les reconstruit donc à partir de l'inventaire « Devant ».
fn badge_from_item_name(name: &str) -> Option<&'static str> {
    let n = name.trim().to_lowercase();
    // On ne garde que les épingles officielles « … Badge » (pas les UGC).
    if !n.contains("badge") && !n.contains("club") {
        return None;
    }
    if n.contains("welcome") || n.contains("builders club") || n.contains("to the club") {
        return Some("Welcome To The Club");
    }
    if n.contains("veteran") {
        return Some("Veteran");
    }
    if n.contains("friendship") {
        return Some("Friendship");
    }
    if n.contains("ambassador") {
        return Some("Ambassador");
    }
    if n.contains("inviter") {
        return Some("Inviter");
    }
    if n.contains("homestead") {
        return Some("Homestead");
    }
    if n.contains("bricksmith") {
        return Some("Bricksmith");
    }
    if n.contains("official model maker") {
        return Some("Official Model Maker");
    }
    if n.contains("combat initiation") {
        return Some("Combat Initiation");
    }
    if n.contains("warrior") {
        return Some("Warrior");
    }
    if n.contains("bloxxer") {
        return Some("Bloxxer");
    }
    if n.contains("administrator") {
        return Some("Administrator");
    }
    None
}

/// Description courte affichée sous le nom du badge.
pub fn badge_hint(name: &str) -> &'static str {
    match name {
        "Welcome To The Club" => "Ancien membre du Builders Club (2007-2019)",
        "Veteran" => "Compte âgé d'au moins un an",
        "Friendship" => "Au moins 20 amis",
        "Ambassador" => "Programme Ambassador (2009-2012)",
        "Inviter" => "Programme Inviter (2009-2013)",
        "Homestead" => "Une place personnelle visitée 100 fois",
        "Bricksmith" => "Une place personnelle visitée 1 000 fois",
        "Official Model Maker" => "Créations mises en avant par Roblox",
        "Combat Initiation" => "10 victoires en combat classique",
        "Warrior" => "100 victoires en combat classique",
        "Bloxxer" => "250 victoires ou plus, plus de KO que de wipeouts",
        "Administrator" => "Compte officiel d'administrateur Roblox",
        _ => "",
    }
}

fn fetch_system_badges(client: &Client, id: u64) -> (State, Vec<SystemBadge>) {
    let url = format!(
        "https://inventory.roblox.com/v2/users/{id}/inventory?assetTypes=FrontAccessory&limit=100&sortOrder=Desc"
    );
    match get_value(client, &url) {
        Fetch::Ok(v) => {
            let mut badges: Vec<SystemBadge> = Vec::new();
            for item in arr(&v, "data") {
                let name = s(item, "name");
                if let Some(badge) = badge_from_item_name(&name) {
                    if badges.iter().any(|b| b.badge == badge) {
                        continue;
                    }
                    badges.push(SystemBadge {
                        badge: badge.to_string(),
                        item_name: name,
                        asset_id: u(item, "assetId").unwrap_or(0),
                        granted: opt_s(item, "created"),
                    });
                }
            }
            (State::Ok, badges)
        }
        other => (State::from_fetch(&other), Vec::new()),
    }
}

fn fetch_game_badges(client: &Client, id: u64) -> (State, Vec<GameBadge>) {
    let url = format!("https://badges.roblox.com/v1/users/{id}/badges?limit=25&sortOrder=Desc");
    match get_auth_blocked(client, &url) {
        Fetch::Ok(v) => {
            let list: Vec<GameBadge> = arr(&v, "data")
                .iter()
                .map(|b| GameBadge {
                    id: u(b, "id").unwrap_or(0),
                    name: s(b, "name"),
                    game: b
                        .get("awardingUniverse")
                        .and_then(|a| opt_s(a, "name")),
                    place_id: b
                        .get("awardingUniverse")
                        .and_then(|a| u(a, "rootPlaceId")),
                })
                .collect();
            (State::Ok, list)
        }
        other => (State::from_fetch(&other), Vec::new()),
    }
}

/* -------------------------------- inventaire ----------------------------- */

#[derive(Default)]
pub struct InventoryPage {
    pub items: Vec<Item>,
    pub next_cursor: Option<String>,
    /// `true` quand la page vient d'un « Charger plus » (à ajouter à la liste).
    pub append: bool,
}

pub fn fetch_inventory(
    client: &Client,
    id: u64,
    asset_type: &str,
    cursor: Option<&str>,
) -> Result<InventoryPage, String> {
    let mut url = format!(
        "https://inventory.roblox.com/v2/users/{id}/inventory?assetTypes={asset_type}&limit=50&sortOrder=Desc"
    );
    if let Some(c) = cursor {
        url.push_str("&cursor=");
        url.push_str(c);
    }

    let value = match get_value(client, &url) {
        Fetch::Ok(v) => v,
        Fetch::Private => return Err("PRIVE".into()),
        Fetch::Blocked => return Err("BLOQUE".into()),
        Fetch::Err(e) => return Err(e),
    };

    let mut items: Vec<Item> = arr(&value, "data")
        .iter()
        .map(|i| Item {
            asset_id: u(i, "assetId").unwrap_or(0),
            name: s(i, "name"),
            asset_type: s(i, "assetType"),
            acquired: opt_s(i, "created"),
            ..Default::default()
        })
        .collect();

    // Miniatures de la page (une seule requête groupée).
    let ids: Vec<u64> = items.iter().map(|i| i.asset_id).collect();
    if asset_type != "Audio" {
        for (item, image) in items.iter_mut().zip(thumbs_assets(client, &ids)) {
            item.image = image;
        }
    }

    Ok(InventoryPage {
        items,
        next_cursor: opt_s(&value, "nextPageCursor"),
        append: cursor.is_some(),
    })
}

/// Fiche détaillée d'un objet (appelée au clic sur l'objet).
/// Renvoie `Err` quand la fiche n'existe pas : l'interface n'affiche alors
/// simplement rien, au lieu d'une fiche vide.
pub fn fetch_item_details(client: &Client, item: &Item) -> Result<Item, String> {
    let mut out = item.clone();
    let url = format!("https://economy.roblox.com/v2/assets/{}/details", item.asset_id);
    if let Fetch::Ok(v) = get_value(client, &url) {
        out.detailed = true;
        if out.name.is_empty() {
            out.name = s(&v, "Name");
        }
        out.description = opt_s(&v, "Description");
        out.created = opt_s(&v, "Created");
        out.price = u(&v, "PriceInRobux");
        out.for_sale = b(&v, "IsForSale");
        out.limited = b(&v, "IsLimited");
        out.limited_unique = b(&v, "IsLimitedUnique");
        if let Some(details) = v.get("CollectiblesItemDetails") {
            out.total_quantity = u(details, "TotalQuantity");
        }
        if let Some(creator) = v.get("Creator") {
            out.creator = opt_s(creator, "Name");
            out.creator_kind = opt_s(creator, "CreatorType");
            out.creator_verified = b(creator, "HasVerifiedBadge");
        }
    }

    if out.limited || out.limited_unique {
        let url = format!("https://economy.roblox.com/v1/assets/{}/resale-data", item.asset_id);
        if let Fetch::Ok(v) = get_value(client, &url) {
            out.rap = u(&v, "recentAveragePrice");
            out.sales = u(&v, "sales");
        }
    }
    if !out.detailed {
        return Err(format!("fiche indisponible pour l'objet {}", item.asset_id));
    }
    Ok(out)
}

/* --------------------------------- profil -------------------------------- */

/// Récupère toutes les informations publiques du joueur.
pub fn fetch_profile(client: &Client, query: &str) -> Result<Profile, String> {
    let id = resolve_user(client, query)?;

    let user = match get_value(client, &format!("https://users.roblox.com/v1/users/{id}")) {
        Fetch::Ok(v) => v,
        Fetch::Private => return Err("Ce profil est masqué.".into()),
        Fetch::Err(e) => return Err(e),
        Fetch::Blocked => return Err("Profil inaccessible.".into()),
    };

    let mut p = Profile {
        id,
        name: s(&user, "name"),
        display_name: s(&user, "displayName"),
        description: s(&user, "description"),
        created: s(&user, "created"),
        banned: b(&user, "isBanned"),
        verified: b(&user, "hasVerifiedBadge"),
        image_bust: thumb_user(client, id, "avatar-bust").or_else(|| thumb_user(client, id, "avatar-headshot")),
        image_full: thumb_user(client, id, "avatar"),
        ..Default::default()
    };

    for (label, path) in [("friends", "friends"), ("followers", "followers"), ("followings", "followings")] {
        if let Fetch::Ok(v) = get_value(
            client,
            &format!("https://friends.roblox.com/v1/users/{id}/{path}/count"),
        ) {
            let count = u(&v, "count");
            match label {
                "friends" => p.friends = count,
                "followers" => p.followers = count,
                _ => p.followings = count,
            }
        }
    }

    if let Fetch::Ok(v) = get_value(
        client,
        &format!("https://inventory.roblox.com/v1/users/{id}/can-view-inventory"),
    ) {
        p.can_view_inventory = v.get("canView").and_then(|x| x.as_bool());
    }

    if let Fetch::Ok(v) = get_value(
        client,
        &format!("https://groups.roblox.com/v2/users/{id}/groups/roles"),
    ) {
        p.groups = arr(&v, "data")
            .iter()
            .map(|entry| {
                let group = entry.get("group").cloned().unwrap_or(Value::Null);
                let role = entry.get("role").cloned().unwrap_or(Value::Null);
                Group {
                    id: u(&group, "id").unwrap_or(0),
                    name: s(&group, "name"),
                    members: u(&group, "memberCount").unwrap_or(0),
                    role: s(&role, "name"),
                    verified: b(&group, "hasVerifiedBadge"),
                }
            })
            .collect();
    }

    if let Fetch::Ok(v) = get_value(client, &format!("https://friends.roblox.com/v1/users/{id}/friends")) {
        p.friends_list = arr(&v, "data")
            .iter()
            .take(12)
            .map(|f| Friend {
                id: u(f, "id").unwrap_or(0),
                name: s(f, "name"),
                display_name: s(f, "displayName"),
            })
            .collect();
        let ids: Vec<u64> = p.friends_list.iter().map(|f| f.id).collect();
        p.friend_images = thumbs_users(client, &ids);
    }

    if let Fetch::Ok(v) = get_value(
        client,
        &format!("https://users.roblox.com/v1/users/{id}/username-history?limit=25&sortOrder=Desc"),
    ) {
        p.username_history = arr(&v, "data").iter().map(|x| s(x, "name")).collect();
    }

    p.games = fetch_games(
        client,
        &format!("https://games.roblox.com/v2/users/{id}/games?limit=25&sortOrder=Desc"),
    );
    p.favorites = fetch_games(
        client,
        &format!("https://games.roblox.com/v2/users/{id}/favorite/games?limit=25&sortOrder=Desc"),
    );

    // Avatar actuel : on garde les objets (sans les animations, trop nombreuses).
    if let Fetch::Ok(v) = get_value(client, &format!("https://avatar.roblox.com/v1/users/{id}/avatar")) {
        p.avatar_type = s(&v, "playerAvatarType");
        p.avatar_assets = arr(&v, "assets")
            .iter()
            .filter(|a| {
                let kind = a
                    .get("assetType")
                    .and_then(|t| opt_s(t, "name"))
                    .unwrap_or_default();
                !kind.contains("Animation")
            })
            .map(|a| Item {
                asset_id: u(a, "id").unwrap_or(0),
                name: s(a, "name"),
                asset_type: a
                    .get("assetType")
                    .and_then(|t| opt_s(t, "name"))
                    .unwrap_or_default(),
                ..Default::default()
            })
            .collect();
        p.emotes = arr(&v, "emotes").iter().map(|e| s(e, "assetName")).collect();
        let ids: Vec<u64> = p.avatar_assets.iter().map(|a| a.asset_id).collect();
        for (item, image) in p.avatar_assets.iter_mut().zip(thumbs_assets(client, &ids)) {
            item.image = image;
        }
    }

    // Objets limités (collectibles) + RAP total.
    if let Fetch::Ok(v) = get_value(
        client,
        &format!("https://inventory.roblox.com/v1/users/{id}/assets/collectibles?limit=100&sortOrder=Desc"),
    ) {
        p.limited = arr(&v, "data")
            .iter()
            .map(|i| Item {
                asset_id: u(i, "assetId").unwrap_or(0),
                name: s(i, "name"),
                rap: u(i, "recentAveragePrice"),
                serial: u(i, "serialNumber"),
                limited: true,
                ..Default::default()
            })
            .collect();
        p.total_rap = p.limited.iter().filter_map(|i| i.rap).sum();
        let ids: Vec<u64> = p.limited.iter().take(24).map(|i| i.asset_id).collect();
        for (item, image) in p.limited.iter_mut().zip(thumbs_assets(client, &ids)) {
            item.image = image;
        }
    }

    let (state, badges) = fetch_system_badges(client, id);
    p.system_badges_state = state;
    p.system_badges = badges;

    let (state, badges) = fetch_game_badges(client, id);
    p.game_badges_state = state;
    p.game_badges = badges;

    Ok(p)
}

fn fetch_games(client: &Client, url: &str) -> Vec<Game> {
    match get_value(client, url) {
        Fetch::Ok(v) => arr(&v, "data")
            .iter()
            .map(|g| Game {
                id: u(g, "id").unwrap_or(0),
                place_id: g.get("rootPlace").and_then(|p| u(p, "id")),
                name: s(g, "name"),
                visits: u(g, "placeVisits"),
            })
            .collect(),
        _ => Vec::new(),
    }
}
