//! Roblox Lookup — application de bureau Rust.
//!
//! Recherche un joueur Roblox par pseudo ou ID et affiche toutes ses
//! informations publiques : profil, groupes, badges (reconstruits via les
//! épingles d'avatar), avatar, objets limités et inventaire détaillé.
//!
//! Aucun terminal, aucun serveur web : tout se passe dans une fenêtre native.

mod api;
mod app;
mod workers;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 900.0])
            .with_min_inner_size([980.0, 640.0])
            .with_title("Roblox Lookup"),
        ..Default::default()
    };

    eframe::run_native(
        "Roblox Lookup",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
