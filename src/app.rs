//! Rendu de l'interface (egui/eframe).
//!
//! Reprend les cartes de la version web : profil, stats, badges, avatar,
//! limités, groupes, jeux, et l'inventaire par onglets avec fiche détaillée
//! de chaque objet.

use eframe::egui::{self, Color32, RichText, Ui};

use crate::api::{badge_hint, days_since, fmt_date, Game, Group, Item, Profile, State};

/* ---------------------------------- thème -------------------------------- */

pub const BG: Color32 = Color32::from_rgb(15, 23, 42);
const CARD: Color32 = Color32::from_rgb(30, 41, 59);
const CARD_SOFT: Color32 = Color32::from_rgb(36, 48, 68);
const TEXT: Color32 = Color32::from_rgb(226, 232, 240);
const MUTED: Color32 = Color32::from_rgb(148, 163, 184);
const PRIMARY: Color32 = Color32::from_rgb(2, 132, 199);
const PRIMARY_LIGHT: Color32 = Color32::from_rgb(56, 189, 248);
const AMBER: Color32 = Color32::from_rgb(252, 211, 77);
const AMBER_BG: Color32 = Color32::from_rgb(60, 48, 20);
const GREY_BG: Color32 = Color32::from_rgb(43, 52, 66);
const GREY_TEXT: Color32 = Color32::from_rgb(203, 213, 225);
const INDIGO: Color32 = Color32::from_rgb(165, 180, 252);
const GREEN: Color32 = Color32::from_rgb(52, 211, 153);
const RED: Color32 = Color32::from_rgb(248, 113, 113);

pub fn install_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    use egui::style::WidgetVisuals;
    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.extreme_bg_color = Color32::from_rgb(15, 23, 42);
    visuals.faint_bg_color = CARD_SOFT;
    visuals.hyperlink_color = PRIMARY_LIGHT;

    // Les quatre états de widget sont définis en entier (les 6 champs de
    // `WidgetVisuals`), donc aucune valeur n'est héritée par `..base`.
    let radius = egui::CornerRadius::same(6);
    let edge = Color32::from_rgb(51, 65, 85);
    let soft = Color32::from_rgb(71, 85, 105);

    visuals.widgets.noninteractive = WidgetVisuals {
        bg_fill: CARD,
        weak_bg_fill: CARD,
        bg_stroke: egui::Stroke::new(1.0_f32, edge),
        fg_stroke: egui::Stroke::new(1.0_f32, TEXT),
        corner_radius: radius,
        expansion: 0.0,
    };
    visuals.widgets.inactive = WidgetVisuals {
        bg_fill: edge,
        weak_bg_fill: edge,
        bg_stroke: egui::Stroke::NONE,
        fg_stroke: egui::Stroke::new(1.0_f32, TEXT),
        corner_radius: radius,
        expansion: 0.0,
    };
    visuals.widgets.hovered = WidgetVisuals {
        bg_fill: soft,
        weak_bg_fill: soft,
        bg_stroke: egui::Stroke::new(1.0_f32, PRIMARY_LIGHT),
        fg_stroke: egui::Stroke::new(1.0_f32, Color32::WHITE),
        corner_radius: radius,
        expansion: 0.0,
    };
    visuals.widgets.active = WidgetVisuals {
        bg_fill: PRIMARY,
        weak_bg_fill: PRIMARY,
        bg_stroke: egui::Stroke::new(1.0_f32, PRIMARY_LIGHT),
        fg_stroke: egui::Stroke::new(1.0_f32, Color32::WHITE),
        corner_radius: radius,
        expansion: 0.0,
    };
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    ctx.set_style(style);
}

/* -------------------------------- widgets -------------------------------- */

/// Carte de section avec un titre et un badge optionnel à droite.
pub fn card(ui: &mut Ui, title: &str, badge: Option<String>, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85)))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong().size(17.0).color(PRIMARY_LIGHT));
                if let Some(text) = badge {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(text).size(11.0).color(MUTED));
                    });
                }
            });
            ui.add_space(6.0);
            add(ui);
        });
}

fn info_box(ui: &mut Ui, color: Color32, background: Color32, text: &str) {
    egui::Frame::new()
        .fill(background)
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(text).size(13.0).color(color));
            });
        });
}

pub fn state_box(ui: &mut Ui, state: State, private: &str, blocked: &str) {
    match state {
        State::Private => info_box(ui, AMBER, AMBER_BG, &format!("🔒 {private}")),
        State::Blocked => info_box(ui, AMBER, AMBER_BG, &format!("⛔ {blocked}")),
        State::Ok => {}
    }
}

fn stat(ui: &mut Ui, label: &str, value: String, color: Color32) {
    egui::Frame::new()
        .fill(CARD_SOFT)
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(label.to_uppercase()).size(10.0).color(MUTED));
                ui.label(RichText::new(value).size(18.0).strong().color(color));
            });
        });
}

fn number(value: Option<u64>) -> String {
    match value {
        Some(n) => n.to_string(),
        None => "—".to_string(),
    }
}

fn thumbnail(ui: &mut Ui, texture: Option<&egui::TextureHandle>, size: egui::Vec2, caption: &str) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(rect, egui::CornerRadius::same(8), Color32::from_rgb(15, 23, 42));
    if let Some(tex) = texture {
        ui.painter().image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "…",
            egui::FontId::proportional(18.0),
            MUTED,
        );
    }
    if !caption.is_empty() {
        ui.add_space(2.0);
        ui.label(RichText::new(caption).size(11.0).color(TEXT));
    }
}

/// Affiche la grille d'objets et renvoie l'index de l'objet cliqué.
fn item_grid(
    ui: &mut Ui,
    items: &[Item],
    textures: &std::collections::HashMap<u64, egui::TextureHandle>,
    columns: usize,
    height: f32,
) -> Option<usize> {
    let mut clicked = None;
    egui::ScrollArea::vertical()
        .max_height(height)
        .id_salt("grid")
        .show(ui, |ui| {
            egui::Grid::new("items")
                .num_columns(columns)
                .spacing(egui::vec2(8.0, 10.0))
                .show(ui, |ui| {
                    for (index, item) in items.iter().enumerate() {
                        ui.vertical(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(74.0, 74.0), egui::Sense::hover());
                            let id = ui.make_persistent_id(("asset", item.asset_id));
                            let response = ui.interact(rect, id, egui::Sense::click());

                            ui.painter().rect_filled(
                                rect,
                                egui::CornerRadius::same(8),
                                Color32::from_rgb(15, 23, 42),
                            );
                            if let Some(texture) = textures.get(&item.asset_id) {
                                ui.painter().image(
                                    texture.id(),
                                    rect,
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                            if item.limited {
                                ui.painter().text(
                                    rect.left_top() + egui::vec2(5.0, 4.0),
                                    egui::Align2::LEFT_TOP,
                                    "LTD",
                                    egui::FontId::proportional(9.0),
                                    INDIGO,
                                );
                            }
                            if response.hovered() {
                                ui.painter().rect_stroke(
                                    rect,
                                    egui::CornerRadius::same(8),
                                    egui::Stroke::new(1.5_f32, PRIMARY_LIGHT),
                                    egui::StrokeKind::Inside,
                                );
                            }

                            let caption = if item.name.is_empty() {
                                format!("#{}", item.asset_id)
                            } else {
                                item.name.clone()
                            };
                            let price = match (item.rap, item.price) {
                                (Some(rap), _) => format!("{rap} R$"),
                                (None, Some(price)) => format!("{price} R$"),
                                _ => item.asset_type.clone(),
                            };
                            ui.label(RichText::new(caption).size(11.0).color(TEXT));
                            ui.label(RichText::new(price).size(10.0).color(MUTED));

                            if response.clicked() {
                                clicked = Some(index);
                            }
                        });
                        if (index + 1) % columns == 0 {
                            ui.end_row();
                        }
                    }
                });
        });
    clicked
}

/* ------------------------------- application ------------------------------ */

pub struct App {
    query: String,
    profile: Option<Profile>,
    error: Option<String>,
    loading: bool,

    avatar_texture: Option<egui::TextureHandle>,
    avatar_attempted: String,
    item_textures: std::collections::HashMap<u64, egui::TextureHandle>,
    textures_requested: Vec<String>,

    active_tab: usize,
    sort: usize,
    selected: Option<Item>,
    tab_items: Vec<Item>,
    tab_cursor: Option<String>,
    tab_state: State,
    tab_error: Option<String>,
    tab_loaded: bool,

    inventory: crate::workers::InventoryWorker,
    profile_job: Option<crate::workers::Job<Profile>>,
    item_job: Option<crate::workers::Job<Item>>,
    image_job: Option<crate::workers::Job<(String, Vec<u8>, [usize; 2])>>,
}

pub const TABS: &[(&str, &str)] = &[
    ("Hat", "Chapeaux"),
    ("HairAccessory", "Cheveux"),
    ("FaceAccessory", "Visage"),
    ("EyelashAccessory", "Cils"),
    ("EyebrowAccessory", "Sourcils"),
    ("NeckAccessory", "Cou"),
    ("ShoulderAccessory", "Épaules"),
    ("FrontAccessory", "Devant (épingles)"),
    ("BackAccessory", "Dos"),
    ("WaistAccessory", "Taille"),
    ("Shirt", "Chemises 2D"),
    ("TShirt", "T-shirts 2D"),
    ("Pants", "Pantalons 2D"),
    ("ShirtAccessory", "Chemises 3D"),
    ("TShirtAccessory", "T-shirts 3D"),
    ("PantsAccessory", "Pantalons 3D"),
    ("JacketAccessory", "Vestes"),
    ("SweaterAccessory", "Pulls"),
    ("ShortsAccessory", "Shorts"),
    ("DressSkirtAccessory", "Jupes"),
    ("LeftShoeAccessory", "Chaussures G."),
    ("RightShoeAccessory", "Chaussures D."),
    ("SocksAccessory", "Chaussettes"),
    ("Face", "Visages"),
    ("DynamicHead", "Têtes"),
    ("Gear", "Gears"),
    ("Package", "Packs"),
    ("Animation", "Animations"),
    ("EmoteAnimation", "Émotes"),
    ("Decal", "Décals"),
    ("Model", "Modèles"),
    ("Audio", "Audio"),
    ("MeshPart", "Meshes"),
    ("Plugin", "Plugins"),
    ("Video", "Vidéos"),
];

const SORTS: &[&str] = &["Plus récents", "Plus anciens", "Nom (A-Z)", "Prix / RAP"];

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_theme(&cc.egui_ctx);
        Self {
            query: String::new(),
            profile: None,
            error: None,
            loading: false,
            avatar_texture: None,
            avatar_attempted: String::new(),
            item_textures: std::collections::HashMap::new(),
            textures_requested: Vec::new(),
            active_tab: 0,
            sort: 0,
            selected: None,
            tab_items: Vec::new(),
            tab_cursor: None,
            tab_state: State::Ok,
            tab_error: None,
            tab_loaded: false,
            inventory: crate::workers::InventoryWorker::new(),
            profile_job: None,
            item_job: None,
            image_job: None,
        }
    }

    fn search(&mut self) {
        let query = self.query.trim().to_string();
        if query.is_empty() {
            self.error = Some("Entre un pseudo ou un ID.".into());
            return;
        }
        self.error = None;
        self.loading = true;
        self.profile = None;
        self.selected = None;
        self.tab_items.clear();
        self.tab_loaded = false;
        self.tab_error = None;
        self.textures_requested.clear();
        self.item_textures.clear();
        self.avatar_texture = None;
        self.avatar_attempted.clear();
        self.profile_job = Some(crate::workers::Job::spawn(move |client| {
            crate::api::fetch_profile(&client, &query)
        }));
    }

    fn open_item(&mut self, item: Item) {
        self.selected = Some(item.clone());
        self.item_job = Some(crate::workers::Job::spawn(move |client| {
            Ok(crate::api::fetch_item_details(&client, &item))
        }));
    }

    fn poll_jobs(&mut self, ctx: &egui::Context) {
        if let Some(job) = self.profile_job.take() {
            match job.poll() {
                Some(result) => {
                    self.loading = false;
                    match result {
                        Ok(profile) => {
                            let inventory_visible = profile.can_view_inventory != Some(false);
                            self.profile = Some(profile);
                            if inventory_visible {
                                self.select_tab(ctx, 0);
                            }
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
                None => {
                    self.profile_job = Some(job);
                    ctx.request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
        }

        if let Some(job) = self.item_job.take() {
            match job.poll() {
                Some(Ok(detailed)) => {
                    if self.selected.is_some() {
                        self.selected = Some(detailed);
                    }
                }
                Some(Err(_)) => {}
                None => {
                    self.item_job = Some(job);
                    ctx.request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
        }

        if let Some(job) = self.image_job.take() {
            match job.poll() {
                Some(Ok((url, pixels, size))) => {
                    let image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
                    self.avatar_texture =
                        Some(ctx.load_texture(format!("avatar:{url}"), image, egui::TextureOptions::LINEAR));
                }
                Some(Err(_)) => {}
                None => {
                    self.image_job = Some(job);
                    ctx.request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
        }

        self.inventory.poll(ctx);
        if self.inventory.dirty {
            self.inventory.dirty = false;
            if let Some(page) = self.inventory.take_result() {
                match page {
                    Ok(mut page) => {
                        if page.append {
                            self.tab_items.append(&mut page.items);
                        } else {
                            self.tab_items = page.items;
                        }
                        self.tab_cursor = page.next_cursor;
                        self.tab_state = State::Ok;
                        self.tab_error = None;
                    }
                    Err(error) => {
                        self.tab_state = match error.as_str() {
                            "PRIVE" => State::Private,
                            "BLOQUE" => State::Blocked,
                            _ => {
                                self.tab_error = Some(error);
                                State::Ok
                            }
                        };
                    }
                }
                self.tab_loaded = true;
            }
        }
        if self.inventory.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    fn select_tab(&mut self, ctx: &egui::Context, index: usize) {
        self.active_tab = index;
        self.selected = None;
        self.tab_items.clear();
        self.tab_cursor = None;
        self.tab_loaded = false;
        self.tab_error = None;
        self.tab_state = State::Ok;
        if let Some(id) = self.profile.as_ref().map(|p| p.id) {
            self.inventory.load(id, TABS[index].0, None);
            ctx.request_repaint();
        }
    }

    fn load_more(&mut self, ctx: &egui::Context) {
        if let (Some(id), Some(cursor)) = (self.profile.as_ref().map(|p| p.id), self.tab_cursor.clone()) {
            self.inventory.load(id, TABS[self.active_tab].0, Some(cursor));
            ctx.request_repaint();
        }
    }

    /// Demande les miniatures manquantes à la couche images (il suffit de
    /// fournir les URLs : le rendu les affiche dès qu'elles arrivent).
    fn request_images(&mut self, ctx: &egui::Context, profile: &Profile) {
        // Avatar du joueur : une seule image à la fois (grande taille).
        if self.avatar_texture.is_none() && self.image_job.is_none() {
            if let Some(url) = profile.image_bust.clone().filter(|u| *u != self.avatar_attempted) {
                self.avatar_attempted = url.clone();
                self.image_job = Some(crate::workers::Job::spawn(move |client| {
                    let (pixels, size) = crate::api::download_image(&client, &url)?;
                    Ok((url, pixels, size))
                }));
            }
        }
        // Miniatures d'objets : un lot à la fois, déclenché par le rendu.
        let mut wanted: Vec<(u64, String)> = profile
            .friends_list
            .iter()
            .zip(profile.friend_images.iter())
            .filter_map(|(f, url)| url.clone().map(|u| (f.id, u)))
            .filter(|(id, _)| !self.item_textures.contains_key(id))
            .filter(|(id, _)| !self.textures_requested.contains(&id.to_string()))
            .collect();
        wanted.extend(self
            .tab_items
            .iter()
            .filter(|i| !self.item_textures.contains_key(&i.asset_id))
            .filter_map(|i| i.image.clone().map(|url| (i.asset_id, url)))
            .filter(|(id, _)| !self.textures_requested.contains(&id.to_string()))
            .take(24));
        if !wanted.is_empty() {
            for (id, _) in &wanted {
                self.textures_requested.push(id.to_string());
            }
            self.inventory.request_images(wanted, ctx.clone());
        }
    }

    /// Récupère les textures arrivées depuis la couche images.
    fn collect_images(&mut self, ctx: &egui::Context) {
        for (id, pixels, size) in self.inventory.take_images() {
            let image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
            let texture = ctx.load_texture(format!("asset-{id}"), image, egui::TextureOptions::LINEAR);
            self.item_textures.insert(id, texture);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_jobs(ctx);
        self.collect_images(ctx);

        // Barre de recherche
        egui::TopBottomPanel::top("top")
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(18, 14)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("🔎 Roblox Lookup").size(24.0).strong().color(PRIMARY_LIGHT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let button = egui::Button::new(RichText::new("Rechercher").strong().color(Color32::WHITE))
                            .fill(PRIMARY);
                        if ui.add(button).clicked() && !self.loading {
                            self.search();
                        }
                        let response = ui.add_sized(
                            [320.0, 30.0],
                            egui::TextEdit::singleline(&mut self.query)
                                .hint_text("Pseudo ou ID Roblox (ex : EThaNN14460)"),
                        );
                        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            self.search();
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(18)))
            .show(ctx, |ui| {
                if self.loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new("Recherche des informations publiques…").color(MUTED));
                    });
                }
                if let Some(error) = &self.error {
                    info_box(ui, RED, Color32::from_rgb(60, 26, 26), error);
                }

                let Some(profile) = self.profile.clone() else {
                    ui.add_space(40.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Cherche un joueur pour voir son profil").size(16.0).color(MUTED));
                        ui.label(
                            RichText::new("Profil, groupes, badges, avatar, inventaire détaillé des objets.")
                                .size(12.0)
                                .color(MUTED),
                        );
                    });
                    return;
                };

                self.request_images(ctx, &profile);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.header(ui, &profile);
                    ui.add_space(10.0);
                    self.stats(ui, &profile);
                    ui.add_space(10.0);
                    self.inventory_card(ui, &profile);
                    ui.add_space(10.0);

                    ui.columns(2, |columns| {
                        self.limited_card(&mut columns[0], &profile);
                        self.avatar_card(&mut columns[1], &profile);
                    });
                    ui.add_space(10.0);
                    ui.columns(2, |columns| {
                        self.badges_card(&mut columns[0], &profile);
                        self.game_badges_card(&mut columns[1], &profile);
                    });
                    ui.add_space(10.0);
                    ui.columns(2, |columns| {
                        self.friends_card(&mut columns[0], &profile);
                        self.groups_card(&mut columns[1], &profile);
                    });
                    ui.add_space(10.0);
                    ui.columns(2, |columns| {
                        self.games_card(&mut columns[0], "Jeux créés", &profile.games, "Aucun jeu public créé.");
                        self.games_card(&mut columns[1], "Jeux favoris", &profile.favorites, "Aucun jeu favori (ou liste privée).");
                    });
                    ui.add_space(10.0);
                    card(ui, "Anciens pseudos", None, |ui| {
                        if profile.username_history.is_empty() {
                            ui.label(RichText::new("Aucun ancien pseudo.").color(MUTED).size(13.0));
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                for name in &profile.username_history {
                                    ui.label(RichText::new(name).color(TEXT).size(12.0));
                                }
                            });
                        }
                    });
                    ui.add_space(14.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(
                                "Seules les données publiques de l'API Roblox sont utilisées. Le statut en ligne et le Premium ne sont pas disponibles.",
                            )
                            .size(11.0)
                            .color(MUTED),
                        );
                    });
                    ui.add_space(20.0);
                });
            });

        // Fiche détaillée de l'objet sélectionné (fenêtre flottante).
        if let Some(item) = self.selected.clone() {
            let mut open = true;
            egui::Window::new(item.name.clone())
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(460.0)
                .show(ctx, |ui| self.item_sheet(ui, &item));
            if !open {
                self.selected = None;
            }
        }
    }
}

impl App {
    fn header(&self, ui: &mut Ui, profile: &Profile) {
        egui::Frame::new()
            .fill(CARD)
            .corner_radius(egui::CornerRadius::same(14))
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(150.0, 150.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, egui::CornerRadius::same(10), Color32::from_rgb(15, 23, 42));
                    if let Some(texture) = &self.avatar_texture {
                        ui.painter().image(
                            texture.id(),
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&profile.display_name).size(26.0).strong());
                            if profile.verified {
                                ui.label(RichText::new("✔").color(PRIMARY_LIGHT).size(18.0));
                            }
                            if profile.banned {
                                ui.label(RichText::new("BANNI").color(RED).size(12.0).strong());
                            }
                        });
                        ui.label(RichText::new(format!("@{}", profile.name)).color(MUTED));
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("ID {}", profile.id)).size(13.0).color(TEXT));
                            ui.label(RichText::new("·").color(MUTED));
                            ui.label(
                                RichText::new(format!("Créé le {}", fmt_date(&profile.created)))
                                    .size(13.0)
                                    .color(TEXT),
                            );
                            if let Some(days) = days_since(&profile.created) {
                                let years = days / 365;
                                let months = (days % 365) / 30;
                                ui.label(
                                    RichText::new(format!("({days} jours, {years} an(s), {months} mois)"))
                                        .size(13.0)
                                        .color(MUTED),
                                );
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(if profile.description.trim().is_empty() {
                                "Aucune description."
                            } else {
                                profile.description.trim()
                            })
                            .size(13.0)
                            .color(TEXT),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.hyperlink_to(
                                "Voir sur Roblox ↗",
                                format!("https://www.roblox.com/users/{}/profile", profile.id),
                            );
                        });
                    });
                });
            });
    }

    fn stats(&self, ui: &mut Ui, profile: &Profile) {
        ui.horizontal(|ui| {
            ui.columns(4, |columns| {
                stat(&mut columns[0], "Amis", number(profile.friends), PRIMARY_LIGHT);
                stat(&mut columns[1], "Followers", number(profile.followers), PRIMARY_LIGHT);
                stat(&mut columns[2], "Suivis", number(profile.followings), PRIMARY_LIGHT);
                let (label, color) = match profile.can_view_inventory {
                    Some(true) => ("Public", GREEN),
                    Some(false) => ("Privé", AMBER),
                    None => ("?", MUTED),
                };
                stat(&mut columns[3], "Inventaire", label.to_string(), color);
            });
        });
    }

    fn inventory_card(&mut self, ui: &mut Ui, profile: &Profile) {
        egui::Frame::new()
            .fill(CARD)
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Inventaire complet").strong().size(17.0).color(PRIMARY_LIGHT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("sort")
                            .selected_text(SORTS[self.sort])
                            .show_ui(ui, |ui| {
                                for (index, label) in SORTS.iter().enumerate() {
                                    ui.selectable_value(&mut self.sort, index, *label);
                                }
                            });
                        ui.label(RichText::new("Tri :").size(12.0).color(MUTED));
                    });
                });

                if profile.can_view_inventory == Some(false) {
                    info_box(ui, AMBER, AMBER_BG, "🔒 L'inventaire de ce joueur est en privé.");
                    return;
                }

                ui.add_space(4.0);
                egui::ScrollArea::horizontal().id_salt("tabs").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (index, (_, label)) in TABS.iter().enumerate() {
                            let selected = index == self.active_tab;
                            let button = egui::Button::new(
                                RichText::new(*label).size(12.0).color(if selected {
                                    Color32::WHITE
                                } else {
                                    TEXT
                                }),
                            )
                            .fill(if selected { PRIMARY } else { CARD_SOFT });
                            if ui.add(button).clicked() {
                                self.select_tab(ui.ctx(), index);
                            }
                        }
                    });
                });
                ui.add_space(6.0);

                if self.active_tab == 7 {
                    ui.label(
                        RichText::new("ℹ️ Les épingles des badges Roblox (Veteran, Friendship…) se trouvent ici.")
                            .size(11.0)
                            .color(MUTED),
                    );
                }

                if !self.tab_loaded {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new("Chargement de la catégorie…").color(MUTED));
                    });
                    return;
                }
                if self.tab_state != State::Ok {
                    state_box(
                        ui,
                        self.tab_state,
                        "L'inventaire de ce joueur est en privé.",
                        "Roblox refuse l'accès à cette catégorie d'inventaire.",
                    );
                    return;
                }
                if let Some(error) = &self.tab_error {
                    info_box(ui, AMBER, AMBER_BG, &format!("⚠️ {error}"));
                }

                let mut items = self.tab_items.clone();
                sort_items(&mut items, self.sort);

                if items.is_empty() {
                    ui.label(RichText::new("Aucun objet dans cette catégorie.").color(MUTED).size(13.0));
                    return;
                }

                let limited = items.iter().filter(|i| i.limited).count();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} objet(s) chargé(s)", items.len()))
                            .size(12.0)
                            .color(MUTED),
                    );
                    if limited > 0 {
                        ui.label(RichText::new(format!("· {limited} limité(s)")).size(12.0).color(INDIGO));
                    }
                    ui.label(
                        RichText::new("· clique sur un objet pour sa fiche")
                            .size(11.0)
                            .color(MUTED),
                    );
                });

                let columns = 6;
                if let Some(index) = item_grid(ui, &items, &self.item_textures, columns, 250.0) {
                    let item = items[index].clone();
                    self.open_item(item);
                }

                ui.horizontal(|ui| {
                    if self.tab_cursor.is_some() {
                        if ui.button("Charger plus").clicked() {
                            self.load_more(ui.ctx());
                        }
                    }
                    if self.inventory.busy {
                        ui.spinner();
                    }
                });
            });
    }

    fn limited_card(&self, ui: &mut Ui, profile: &Profile) {
        card(ui, "Objets Limited", Some(format!("{} R$ de RAP", profile.total_rap)), |ui| {
            if profile.can_view_inventory == Some(false) {
                info_box(ui, AMBER, AMBER_BG, "🔒 L'inventaire de ce joueur est en privé.");
                return;
            }
            if profile.limited.is_empty() {
                ui.label(RichText::new("Aucun objet Limited.").color(MUTED).size(13.0));
                return;
            }
            egui::ScrollArea::vertical().max_height(220.0).id_salt("limited").show(ui, |ui| {
                for item in &profile.limited {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&item.name).size(12.0).color(TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut text = String::new();
                            if let Some(serial) = item.serial {
                                text.push_str(&format!("#{serial} · "));
                            }
                            text.push_str(&match item.rap {
                                Some(rap) => format!("{rap} R$"),
                                None => "—".to_string(),
                            });
                            ui.label(RichText::new(text).size(11.0).color(MUTED));
                        });
                    });
                }
            });
        });
    }

    fn avatar_card(&self, ui: &mut Ui, profile: &Profile) {
        card(ui, "Avatar actuel", Some(format!("Type {}", profile.avatar_type)), |ui| {
            if profile.avatar_assets.is_empty() {
                ui.label(RichText::new("Aucun accessoire.").color(MUTED).size(13.0));
                return;
            }
            egui::ScrollArea::vertical().max_height(240.0).id_salt("avatar-assets").show(ui, |ui| {
                for item in &profile.avatar_assets {
                    ui.horizontal(|ui| {
                        let texture = self.item_textures.get(&item.asset_id);
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, egui::CornerRadius::same(4), Color32::from_rgb(15, 23, 42));
                        if let Some(tex) = texture {
                            ui.painter().image(
                                tex.id(),
                                rect,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&item.name).size(12.0).color(TEXT));
                            ui.label(RichText::new(&item.asset_type).size(10.0).color(MUTED));
                        });
                    });
                }
            });
            if !profile.emotes.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("Émotes équipées : {}", profile.emotes.join(", ")))
                        .size(11.0)
                        .color(MUTED),
                );
            }
        });
    }

    /// Carte « badges Roblox officiels ».
    ///
    /// Règle de la maquette : l'API des badges système renvoie 404 depuis le
    /// retrait des badges de profil (10/02/2026), donc la carte affiche un
    /// encart **gris** « Information indisponible (erreur 404). ». Comme ces
    /// badges ont été convertis en épingles d'avatar, on les reconstruit juste
    /// en dessous depuis l'inventaire.
    fn badges_card(&self, ui: &mut Ui, profile: &Profile) {
        card(ui, "Badges Roblox officiels", Some("carte système".to_string()), |ui| {
            info_box(
                ui,
                GREY_TEXT,
                GREY_BG,
                "Information indisponible (erreur 404). Roblox a retiré les badges système des profils le 10/02/2026.",
            );
            ui.add_space(4.0);

            if profile.system_badges_state != State::Ok {
                state_box(
                    ui,
                    profile.system_badges_state,
                    "Inventaire privé : impossible de vérifier les épingles de badges.",
                    "Roblox refuse l'accès à l'inventaire : impossible de vérifier les épingles.",
                );
                return;
            }
            if profile.system_badges.is_empty() {
                ui.label(RichText::new("Aucune épingle de badge dans l'inventaire public.").color(MUTED).size(13.0));
                return;
            }
            ui.label(
                RichText::new("Retrouvés via les épingles d'avatar offertes aux détenteurs :")
                    .size(11.0)
                    .color(MUTED),
            );
            ui.add_space(2.0);
            for badge in &profile.system_badges {
                egui::Frame::new()
                    .fill(CARD_SOFT)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&badge.badge).strong().color(INDIGO));
                            if let Some(date) = &badge.granted {
                                ui.label(
                                    RichText::new(format!("obtenu le {}", fmt_date(date)))
                                        .size(11.0)
                                        .color(MUTED),
                                );
                            }
                        });
                        let hint = badge_hint(&badge.badge);
                        if !hint.is_empty() {
                            ui.label(RichText::new(hint).size(11.0).color(MUTED));
                        }
                    });
                ui.add_space(2.0);
            }
        });
    }

    /// Carte « derniers badges de jeux » : encart **ambre** « Les badges sont
    /// privés. » comme sur la maquette ; le détail (403 d'authentification) est
    /// précisé en dessous pour ne pas faire croire à un réglage du joueur.
    fn game_badges_card(&self, ui: &mut Ui, profile: &Profile) {
        card(ui, "Derniers badges de jeux", Some("expériences".to_string()), |ui| {
            match profile.game_badges_state {
                State::Ok => {}
                _ => {
                    info_box(ui, AMBER, AMBER_BG, "🔒 Les badges sont privés.");
                    info_box(
                        ui,
                        GREY_TEXT,
                        GREY_BG,
                        "Détail technique : l'API des badges de jeux répond maintenant « authentification requise » (403), elle n'est donc plus lisible sans compte connecté.",
                    );
                    return;
                }
            }
            if profile.game_badges.is_empty() {
                ui.label(RichText::new("Aucun badge de jeu public.").color(MUTED).size(13.0));
                return;
            }
            egui::ScrollArea::vertical().max_height(220.0).id_salt("game-badges").show(ui, |ui| {
                for badge in &profile.game_badges {
                    egui::Frame::new()
                        .fill(CARD_SOFT)
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.label(RichText::new(&badge.name).size(12.0).color(TEXT));
                            if let Some(game) = &badge.game {
                                ui.label(RichText::new(game).size(10.0).color(MUTED));
                            }
                        });
                }
            });
        });
    }

    fn friends_card(&self, ui: &mut Ui, profile: &Profile) {
        card(ui, "Amis", Some(format!("{} au total", number(profile.friends))), |ui| {
            if profile.friends_list.is_empty() {
                ui.label(RichText::new("Aucun ami.").color(MUTED).size(13.0));
                return;
            }
            ui.horizontal_wrapped(|ui| {
                for friend in &profile.friends_list {
                    ui.vertical(|ui| {
                        thumbnail(ui, self.item_textures.get(&friend.id), egui::vec2(52.0, 52.0), "");
                        ui.label(RichText::new(&friend.display_name).size(10.0).color(TEXT));
                    });
                }
            });
        });
    }

    fn groups_card(&self, ui: &mut Ui, profile: &Profile) {
        card(ui, "Groupes", Some(format!("{} groupes", profile.groups.len())), |ui| {
            if profile.groups.is_empty() {
                ui.label(RichText::new("Aucun groupe.").color(MUTED).size(13.0));
                return;
            }
            egui::ScrollArea::vertical().max_height(220.0).id_salt("groups").show(ui, |ui| {
                for Group { name, role, members, verified, .. } in &profile.groups {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(name).size(12.0).color(PRIMARY_LIGHT));
                        if *verified {
                            ui.label(RichText::new("✔").size(10.0).color(PRIMARY_LIGHT));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{role} · {members} membres"))
                                    .size(11.0)
                                    .color(MUTED),
                            );
                        });
                    });
                }
            });
        });
    }

    fn games_card(&self, ui: &mut Ui, title: &str, games: &[Game], empty: &str) {
        card(ui, title, None, |ui| {
            if games.is_empty() {
                ui.label(RichText::new(empty).color(MUTED).size(13.0));
                return;
            }
            egui::ScrollArea::vertical().max_height(200.0).id_salt(title).show(ui, |ui| {
                for game in games {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&game.name).size(12.0).color(PRIMARY_LIGHT));
                        if let Some(visits) = game.visits {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("{visits} visites")).size(11.0).color(MUTED));
                            });
                        }
                    });
                }
            });
        });
    }

    /// Fiche détaillée d'un objet (équivalent du `AssetSheet` de la version web).
    fn item_sheet(&self, ui: &mut Ui, item: &Item) {
        ui.horizontal(|ui| {
            let texture = self.item_textures.get(&item.asset_id);
            thumbnail(ui, texture, egui::vec2(96.0, 96.0), "");
            ui.vertical(|ui| {
                ui.label(RichText::new(&item.name).size(18.0).strong());
                if !item.asset_type.is_empty() {
                    ui.label(RichText::new(&item.asset_type).size(12.0).color(MUTED));
                }
                ui.horizontal_wrapped(|ui| {
                    if item.limited_unique {
                        ui.label(RichText::new("Limited Unique").size(11.0).color(AMBER));
                    } else if item.limited {
                        ui.label(RichText::new("Limited").size(11.0).color(INDIGO));
                    }
                    if item.for_sale {
                        ui.label(RichText::new("En vente").size(11.0).color(GREEN));
                    } else if item.detailed {
                        ui.label(RichText::new("Hors vente").size(11.0).color(MUTED));
                    }
                });
            });
        });

        ui.add_space(6.0);
        if !item.detailed {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Chargement de la fiche…").size(12.0).color(MUTED));
            });
            return;
        }

        ui.label(
            RichText::new(
                item.description
                    .as_deref()
                    .filter(|d| !d.trim().is_empty())
                    .unwrap_or("Pas de description."),
            )
            .size(12.0)
            .color(TEXT),
        );

        ui.add_space(8.0);
        egui::Grid::new("item-fields").num_columns(2).spacing([14.0, 4.0]).show(ui, |ui| {
            if let Some(creator) = &item.creator {
                ui.label(RichText::new("Créateur").size(11.0).color(MUTED));
                let suffix = if item.creator_verified { " ✔" } else { "" };
                let kind = match item.creator_kind.as_deref() {
                    Some("Group") => " (groupe)",
                    _ => "",
                };
                ui.label(RichText::new(format!("{creator}{kind}{suffix}")).size(12.0).color(TEXT));
                ui.end_row();
            }
            let price = match (item.rap, item.price) {
                (Some(rap), _) => format!("{rap} R$ (RAP)"),
                (None, Some(price)) => format!("{price} R$"),
                _ => "Offert / hors vente".to_string(),
            };
            ui.label(RichText::new("Prix").size(11.0).color(MUTED));
            ui.label(RichText::new(price).size(12.0).color(TEXT));
            ui.end_row();

            if let Some(sales) = item.sales {
                ui.label(RichText::new("Ventes").size(11.0).color(MUTED));
                ui.label(RichText::new(sales.to_string()).size(12.0).color(TEXT));
                ui.end_row();
            }
            if let Some(quantity) = item.total_quantity.filter(|q| *q > 0) {
                ui.label(RichText::new("Quantité").size(11.0).color(MUTED));
                ui.label(RichText::new(format!("{quantity} exemplaires")).size(12.0).color(TEXT));
                ui.end_row();
            }
            if let Some(acquired) = &item.acquired {
                ui.label(RichText::new("Obtenu").size(11.0).color(MUTED));
                ui.label(RichText::new(fmt_date(acquired)).size(12.0).color(TEXT));
                ui.end_row();
            }
            if let Some(created) = &item.created {
                ui.label(RichText::new("Parution").size(11.0).color(MUTED));
                ui.label(RichText::new(fmt_date(created)).size(12.0).color(TEXT));
                ui.end_row();
            }
        });

        ui.add_space(8.0);
        ui.hyperlink_to(
            "Voir sur le catalogue Roblox ↗",
            format!("https://www.roblox.com/catalog/{}", item.asset_id),
        );
    }
}

fn sort_items(items: &mut [Item], sort: usize) {
    match sort {
        1 => items.sort_by(|a, b| {
            a.acquired
                .clone()
                .unwrap_or_default()
                .cmp(&b.acquired.clone().unwrap_or_default())
        }),
        2 => items.sort_by_key(|i| i.name.to_lowercase()),
        3 => items.sort_by_key(|i| std::cmp::Reverse(i.rap.or(i.price).unwrap_or(0))),
        _ => items.sort_by(|a, b| {
            b.acquired
                .clone()
                .unwrap_or_default()
                .cmp(&a.acquired.clone().unwrap_or_default())
        }),
    }
}
