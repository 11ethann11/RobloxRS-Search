use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::io::{self, Write};
use std::time::Duration;

/// Résultat d'un appel API : OK, privé (403) ou indisponible.
enum Section {
    Ok(Value),
    Private,
    Unavailable(String),
}

fn call(client: &Client, url: &str, body: Option<Value>) -> Section {
    let req = match body {
        Some(b) => client.post(url).json(&b),
        None => client.get(url),
    };
    match req.send() {
        Ok(res) => {
            let status = res.status();
            if status.as_u16() == 403 {
                Section::Private
            } else if !status.is_success() {
                Section::Unavailable(format!("HTTP {}", status.as_u16()))
            } else {
                match res.json::<Value>() {
                    Ok(v) => Section::Ok(v),
                    Err(e) => Section::Unavailable(e.to_string()),
                }
            }
        }
        Err(e) => Section::Unavailable(e.to_string()),
    }
}

fn resolve_id(client: &Client, query: &str) -> Option<u64> {
    let q = query.trim().trim_start_matches('@');
    if q.is_empty() {
        return None;
    }
    if q.chars().all(|c| c.is_ascii_digit()) {
        if let Section::Ok(_) = call(client, &format!("https://users.roblox.com/v1/users/{q}"), None) {
            return q.parse().ok();
        }
    }
    if let Section::Ok(v) = call(
        client,
        "https://users.roblox.com/v1/usernames/users",
        Some(json!({ "usernames": [q], "excludeBannedUsers": false })),
    ) {
        return v["data"][0]["id"].as_u64();
    }
    None
}

fn title(t: &str) {
    println!("\n=== {t} ===");
}

fn show_state(s: &Section, private_msg: &str) -> Option<Value> {
    match s {
        Section::Ok(v) => Some(v.clone()),
        Section::Private => {
            println!("  [PRIVE] {private_msg}");
            None
        }
        Section::Unavailable(e) => {
            println!("  [!] Indisponible ({e})");
            None
        }
    }
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("—").to_string()
}

fn n(v: &Value) -> String {
    v.as_u64().map(|x| x.to_string()).unwrap_or_else(|| "—".into())
}

/// Inventaire complet, categorie par categorie (limite Roblox : 20 requetes/min -> on patiente sur 429).
fn full_inventory(client: &Client, id: u64) {
    const TYPES: [&str; 22] = [
        "Hat", "HairAccessory", "FaceAccessory", "NeckAccessory", "ShoulderAccessory", "FrontAccessory",
        "BackAccessory", "WaistAccessory", "Shirt", "TShirt", "Pants", "Face", "Gear", "Package",
        "Animation", "EmoteAnimation", "Decal", "Model", "Audio", "MeshPart", "Plugin", "Video",
    ];
    const MAX_PAGES: usize = 5; // 5 x 100 = 500 objets max par categorie

    println!("\n  --- Inventaire complet ---");
    let mut total = 0usize;
    for t in TYPES {
        let mut cursor = String::new();
        let mut names: Vec<String> = Vec::new();
        let mut more = false;
        'pages: for _ in 0..MAX_PAGES {
            let url = format!(
                "https://inventory.roblox.com/v2/users/{id}/inventory?assetTypes={t}&limit=100&sortOrder=Desc{}",
                if cursor.is_empty() { String::new() } else { format!("&cursor={cursor}") }
            );
            let mut tries = 0;
            let page = loop {
                match call(client, &url, None) {
                    Section::Unavailable(e) if e == "HTTP 429" && tries < 4 => {
                        tries += 1;
                        std::thread::sleep(Duration::from_secs(6));
                    }
                    other => break other,
                }
            };
            match page {
                Section::Ok(v) => {
                    for i in v["data"].as_array().cloned().unwrap_or_default() {
                        names.push(s(&i["name"]));
                    }
                    match v["nextPageCursor"].as_str() {
                        Some(c) => { cursor = c.to_string(); more = true; }
                        None => { more = false; break 'pages; }
                    }
                }
                Section::Private => { println!("  [PRIVE] Inventaire prive"); return; }
                Section::Unavailable(e) => { println!("  {t:<18} [!] Indisponible ({e})"); break 'pages; }
            }
        }
        if !names.is_empty() {
            total += names.len();
            println!("  {t:<18} {}{}", names.len(), if more { "+" } else { "" });
            for name in names.iter().take(5) {
                println!("      - {name}");
            }
            if names.len() > 5 { println!("      ... et {} autres", names.len() - 5); }
        }
    }
    println!("  Total charge : {total} objets");
}

fn lookup(client: &Client, query: &str) {
    let id = match resolve_id(client, query) {
        Some(id) => id,
        None => {
            eprintln!("[ERREUR] Joueur introuvable : {query}");
            return;
        }
    };

    let user = match call(client, &format!("https://users.roblox.com/v1/users/{id}"), None) {
        Section::Ok(v) => v,
        _ => {
            eprintln!("[ERREUR] Impossible de récupérer l'utilisateur {id}");
            return;
        }
    };

    println!("\n==============================");
    println!("{} (@{})", s(&user["displayName"]), s(&user["name"]));
    println!("==============================");
    println!("ID           : {id}");
    println!("Profil       : https://www.roblox.com/users/{id}/profile");
    if let Some(c) = user["created"].as_str() {
        if let Ok(d) = c.parse::<DateTime<Utc>>() {
            let days = (Utc::now() - d).num_days();
            println!("Création     : {} ({} jours)", d.format("%d/%m/%Y"), days);
        }
    }
    println!("Banni        : {}", if user["isBanned"].as_bool().unwrap_or(false) { "OUI" } else { "non" });
    println!("Vérifié      : {}", if user["hasVerifiedBadge"].as_bool().unwrap_or(false) { "oui" } else { "non" });
    let desc = user["description"].as_str().unwrap_or("").trim();
    println!("Description  : {}", if desc.is_empty() { "(aucune)" } else { desc });

    if let Section::Ok(v) = call(client, &format!("https://thumbnails.roblox.com/v1/users/avatar?userIds={id}&size=420x420&format=Png"), None) {
        println!("Avatar       : {}", s(&v["data"][0]["imageUrl"]));
    }

    title("Social");
    for (label, path) in [("Amis", "friends"), ("Followers", "followers"), ("Suivis", "followings")] {
        if let Section::Ok(v) = call(client, &format!("https://friends.roblox.com/v1/users/{id}/{path}/count"), None) {
            println!("  {label:<10}: {}", n(&v["count"]));
        }
    }

    title("Inventaire");
    // On lit directement l'inventaire : seule une vraie reponse 403 signifie "prive".
    match call(client, &format!("https://inventory.roblox.com/v1/users/{id}/assets/collectibles?limit=100&sortOrder=Desc"), None) {
        Section::Private => println!("  [PRIVE] Inventaire prive"),
        Section::Unavailable(e) => println!("  [!] Indisponible ({e})"),
        Section::Ok(c) => {
            println!("  [PUBLIC] Inventaire public");
            let items = c["data"].as_array().cloned().unwrap_or_default();
            let rap: u64 = items.iter().filter_map(|i| i["recentAveragePrice"].as_u64()).sum();
            println!("  Limiteds : {}{}  |  RAP total : {rap} R$", items.len(), if c["nextPageCursor"].is_null() { "" } else { "+" });
            for i in items.iter().take(15) {
                println!("   - {} ({} R$)", s(&i["name"]), n(&i["recentAveragePrice"]));
            }
            full_inventory(client, id);
        }
    }

    title("Anciens pseudos");
    if let Some(v) = show_state(&call(client, &format!("https://users.roblox.com/v1/users/{id}/username-history?limit=25"), None), "Privé.") {
        let names: Vec<String> = v["data"].as_array().cloned().unwrap_or_default().iter().map(|x| s(&x["name"])).collect();
        println!("  {}", if names.is_empty() { "(aucun)".to_string() } else { names.join(", ") });
    }

    title("Groupes");
    if let Some(v) = show_state(&call(client, &format!("https://groups.roblox.com/v2/users/{id}/groups/roles"), None), "Groupes privés.") {
        let list = v["data"].as_array().cloned().unwrap_or_default();
        if list.is_empty() { println!("  (aucun)"); }
        for g in list.iter().take(20) {
            println!("  - {} [{}] — {} membres", s(&g["group"]["name"]), s(&g["role"]["name"]), n(&g["group"]["memberCount"]));
        }
    }

    title("Badges Roblox officiels");
    if let Some(v) = show_state(&call(client, &format!("https://accountinformation.roblox.com/v1/users/{id}/roblox-badges"), None), "Privé.") {
        let names: Vec<String> = v.as_array().cloned().unwrap_or_default().iter().map(|x| s(&x["name"])).collect();
        println!("  {}", if names.is_empty() { "(aucun)".to_string() } else { names.join(", ") });
    }

    title("Derniers badges de jeux");
    if let Some(v) = show_state(&call(client, &format!("https://badges.roblox.com/v1/users/{id}/badges?limit=10&sortOrder=Desc"), None), "Badges privés.") {
        let list = v["data"].as_array().cloned().unwrap_or_default();
        if list.is_empty() { println!("  (aucun)"); }
        for b in list { println!("  - {}", s(&b["name"])); }
    }

    title("Avatar (objets portés)");
    if let Some(v) = show_state(&call(client, &format!("https://avatar.roblox.com/v1/users/{id}/avatar"), None), "Privé.") {
        println!("  Type : {}", s(&v["playerAvatarType"]));
        for a in v["assets"].as_array().cloned().unwrap_or_default() {
            println!("  - {} ({})", s(&a["name"]), s(&a["assetType"]["name"]));
        }
    }

    title("Amis (12 premiers)");
    if let Some(v) = show_state(&call(client, &format!("https://friends.roblox.com/v1/users/{id}/friends"), None), "Liste d'amis privée.") {
        let list = v["data"].as_array().cloned().unwrap_or_default();
        if list.is_empty() { println!("  (aucun)"); }
        for f in list.iter().take(12) {
            println!("  - {} (@{}) — id {}", s(&f["displayName"]), s(&f["name"]), n(&f["id"]));
        }
    }

    for (label, url) in [
        ("Jeux créés", format!("https://games.roblox.com/v2/users/{id}/games?limit=10&sortOrder=Desc")),
        ("Jeux favoris", format!("https://games.roblox.com/v2/users/{id}/favorite/games?limit=10&sortOrder=Desc")),
    ] {
        title(label);
        if let Some(v) = show_state(&call(client, &url, None), "Liste privée.") {
            let list = v["data"].as_array().cloned().unwrap_or_default();
            if list.is_empty() { println!("  (aucun)"); }
            for g in list {
                println!("  - {} — {} visites", s(&g["name"]), n(&g["placeVisits"]));
            }
        }
    }
    println!();
}

fn main() {
    let client = Client::builder()
        .user_agent("Mozilla/5.0 (compatible; RobloxLookup/1.0)")
        .timeout(Duration::from_secs(10))
        .build()
        .expect("client HTTP");

    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        for a in args {
            lookup(&client, &a);
        }
        return;
    }

    // Mode interactif
    println!("Roblox Lookup — entre un pseudo ou un ID (vide pour quitter)");
    loop {
        print!("> ");
        io::stdout().flush().ok();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() || line.trim().is_empty() {
            break;
        }
        lookup(&client, line.trim());
    }
}
