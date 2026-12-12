//! Rendu de l'interface (egui/eframe).
//!
//! Direction artistique « Aurora » : fond nuit, cartes vitrées arrondies,
//! accents violet / cyan / rose. L'écran combine une bannière dégradée, des
//! tuiles de statistiques, l'inventaire par onglets-pastilles et des cartes
//! secondaires (limités, avatar, badges, amis, groupes, jeux).

use eframe::egui::{self, Color32, RichText, Ui};

use crate::api::{badge_hint, days_since, fmt_date, Game, Group, Item, Profile, State};

/* ---------------------------------- thème -------------------------------- */
//
// Direction artistique « Aurora » : fond nuit bleu-violet, surfaces vitrées,
// accents violet → cyan, coins très arrondis et typographie aérée.

pub const BG: Color32 = Color32::from_rgb(10, 12, 24);
const BG_GLOW: Color32 = Color32::from_rgb(24, 20, 56);
const SURFACE: Color32 = Color32::from_rgb(21, 24, 42);
const SURFACE_HI: Color32 = Color32::from_rgb(30, 34, 58);
const LINE: Color32 = Color32::from_rgb(45, 50, 82);
const TEXT: Color32 = Color32::from_rgb(233, 236, 248);
const MUTED: Color32 = Color32::from_rgb(147, 155, 187);
const ACCENT: Color32 = Color32::from_rgb(139, 92, 246); // violet
const ACCENT_SOFT: Color32 = Color32::from_rgb(167, 139, 250);
const CYAN: Color32 = Color32::from_rgb(34, 211, 238);
const PINK: Color32 = Color32::from_rgb(244, 114, 182);
const AMBER: Color32 = Color32::from_rgb(251, 191, 36);
const INDIGO: Color32 = Color32::from_rgb(165, 180, 252);
const GREEN: Color32 = Color32::from_rgb(52, 211, 153);
const RED: Color32 = Color32::from_rgb(248, 113, 113);
const ON_ACCENT: Color32 = Color32::from_rgb(255, 255, 255);

pub fn install_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    use egui::style::WidgetVisuals;

    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = SURFACE;
    visuals.window_stroke = egui::Stroke::new(1.0_f32, LINE);
    visuals.window_corner_radius = egui::CornerRadius::same(18);
    visuals.menu_corner_radius = egui::CornerRadius::same(12);
    visuals.extreme_bg_color = Color32::from_rgb(14, 16, 32);
    visuals.faint_bg_color = SURFACE_HI;
    visuals.hyperlink_color = CYAN;
    visuals.selection.bg_fill = ACCENT.linear_multiply(0.55);
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT_SOFT);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 12],
        blur: 40,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };

    let radius = egui::CornerRadius::same(10);
    visuals.widgets.noninteractive = WidgetVisuals {
        bg_fill: SURFACE,
        weak_bg_fill: SURFACE,
        bg_stroke: egui::Stroke::new(1.0_f32, LINE),
        fg_stroke: egui::Stroke::new(1.0_f32, TEXT),
        corner_radius: radius,
        expansion: 0.0,
    };
    visuals.widgets.inactive = WidgetVisuals {
        bg_fill: SURFACE_HI,
        weak_bg_fill: SURFACE_HI,
        bg_stroke: egui::Stroke::new(1.0_f32, LINE),
        fg_stroke: egui::Stroke::new(1.0_f32, TEXT),
        corner_radius: radius,
        expansion: 0.0,
    };
    visuals.widgets.hovered = WidgetVisuals {
        bg_fill: Color32::from_rgb(40, 44, 74),
        weak_bg_fill: Color32::from_rgb(40, 44, 74),
        bg_stroke: egui::Stroke::new(1.0_f32, ACCENT_SOFT),
        fg_stroke: egui::Stroke::new(1.0_f32, ON_ACCENT),
        corner_radius: radius,
        expansion: 1.0,
    };
    visuals.widgets.active = WidgetVisuals {
        bg_fill: ACCENT,
        weak_bg_fill: ACCENT,
        bg_stroke: egui::Stroke::new(1.0_f32, ACCENT_SOFT),
        fg_stroke: egui::Stroke::new(1.0_f32, ON_ACCENT),
        corner_radius: radius,
        expansion: 0.0,
    };
    visuals.widgets.open = visuals.widgets.hovered;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(16);
    style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
    style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.5));
    ctx.set_style(style);
}

/* -------------------------------- widgets -------------------------------- */

/// Carte : surface arrondie avec un liseré et un fin dégradé en tête.
pub fn card(ui: &mut Ui, title: &str, badge: Option<String>, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, LINE))
        .corner_radius(egui::CornerRadius::same(18))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // petit trait d'accent vertical
                let (rect, _) = ui.allocate_exact_size(egui::vec2(3.0, 16.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    egui::CornerRadius::same(2),
                    ACCENT_SOFT,
                );
                ui.label(RichText::new(title).strong().size(15.0).color(TEXT));
                if let Some(text) = badge {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        chip_label(ui, &text, MUTED, SURFACE_HI);
                    });
                }
            });
            ui.add_space(10.0);
            add(ui);
        });
}

/// Étiquette arrondie, non cliquable.
fn chip_label(ui: &mut Ui, text: &str, color: Color32, fill: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), egui::FontId::proportional(11.0), color);
    let (rect, _) = ui.allocate_exact_size(galley.size() + egui::vec2(14.0, 5.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, egui::CornerRadius::same(255), fill);
    let pos = rect.center() - galley.size() / 2.0;
    ui.painter().galley(pos, galley, color);
}

/// Onglet / filtre « pastille » cliquable.
fn chip(ui: &mut Ui, text: &str, selected: bool) -> egui::Response {
    let color = if selected { ON_ACCENT } else { TEXT };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), egui::FontId::proportional(12.5), color);
    let (rect, response) = ui.allocate_exact_size(
        galley.size() + egui::vec2(22.0, 10.0),
        egui::Sense::click(),
    );
    let fill = if selected {
        ACCENT
    } else if response.hovered() {
        Color32::from_rgb(40, 44, 74)
    } else {
        SURFACE_HI
    };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(255), fill);
    if response.hovered() && !selected {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same(255),
            egui::Stroke::new(1.0_f32, ACCENT_SOFT),
            egui::StrokeKind::Inside,
        );
    }
    let pos = rect.center() - galley.size() / 2.0;
    ui.painter().galley(pos, galley, color);
    response
}

fn stat(ui: &mut Ui, label: &str, value: String, color: Color32) {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0_f32, LINE))
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(egui::vec2(6.0, 6.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.0, color);
                    ui.label(
                        RichText::new(label.to_uppercase())
                            .size(10.0)
                            .strong()
                            .color(MUTED),
                    );
                });
                ui.add_space(2.0);
                ui.label(RichText::new(value).size(22.0).strong().color(TEXT));
            });
        });
}

/// Miniature arrondie avec un fond discret (et « … » pendant le chargement).
fn thumbnail(ui: &mut Ui, texture: Option<&egui::TextureHandle>, size: egui::Vec2, caption: &str) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(12), Color32::from_rgb(14, 16, 32));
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
                .spacing(egui::vec2(10.0, 14.0))
                .show(ui, |ui| {
                    for (index, item) in items.iter().enumerate() {
                        ui.vertical(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(78.0, 78.0), egui::Sense::hover());
                            let id = ui.make_persistent_id(("asset", item.asset_id));
                            let response = ui.interact(rect, id, egui::Sense::click());

                            let fill = if response.hovered() {
                                Color32::from_rgb(26, 30, 52)
                            } else {
                                Color32::from_rgb(14, 16, 32)
                            };
                            ui.painter().rect_filled(rect, egui::CornerRadius::same(14), fill);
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
                                let tag = egui::Rect::from_min_size(
                                    rect.left_top() + egui::vec2(6.0, 6.0),
                                    egui::vec2(30.0, 14.0),
                                );
                                ui.painter().rect_filled(
                                    tag,
                                    egui::CornerRadius::same(255),
                                    Color32::from_black_alpha(160),
                                );
                                ui.painter().text(
                                    tag.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "LTD",
                                    egui::FontId::proportional(9.0),
                                    AMBER,
                                );
                            }
                            if response.hovered() {
                                ui.painter().rect_stroke(
                                    rect,
                                    egui::CornerRadius::same(14),
                                    egui::Stroke::new(1.5_f32, ACCENT_SOFT),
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
                            ui.add_space(2.0);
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

/// Place une suite de cartes en deux colonnes ; une carte orpheline prend
/// toute la largeur (aucune colonne vide).
fn two_columns<'a>(ui: &mut Ui, cards: Vec<Box<dyn FnOnce(&mut Ui) + 'a>>) {
    let mut iter = cards.into_iter();
    while let Some(left) = iter.next() {
        match iter.next() {
            Some(right) => {
                ui.columns(2, |columns| {
                    left(&mut columns[0]);
                    right(&mut columns[1]);
                });
            }
            None => left(ui),
        }
        ui.add_space(14.0);
    }
}

/// Dégradé violet → cyan → rose, généré une fois puis étiré sur la bannière.
fn gradient_texture(ctx: &egui::Context) -> egui::TextureHandle {
    const W: usize = 96;
    const H: usize = 8;
    let from = [92u8, 60, 220];
    let mid = [34u8, 190, 220];
    let to = [220u8, 90, 190];
    let mut pixels = Vec::with_capacity(W * H * 4);
    for _y in 0..H {
        for x in 0..W {
            let t = x as f32 / (W - 1) as f32;
            let (a, b, k) = if t < 0.5 {
                (from, mid, t * 2.0)
            } else {
                (mid, to, (t - 0.5) * 2.0)
            };
            for i in 0..3 {
                pixels.push((a[i] as f32 * (1.0 - k) + b[i] as f32 * k) as u8);
            }
            pixels.push(235);
        }
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([W, H], &pixels);
    ctx.load_texture("hero-gradient", image, egui::TextureOptions::LINEAR)
}

/* ------------------------------- application ------------------------------ */

pub struct App {
    query: String,
    profile: Option<Profile>,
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
    tab_loaded: bool,
    /// Onglets dont Roblox refuse l'accès : ils sont retirés de la barre.
    blocked_tabs: std::collections::HashSet<usize>,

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
            tab_loaded: false,
            blocked_tabs: std::collections::HashSet::new(),
            inventory: crate::workers::InventoryWorker::new(),
            profile_job: None,
            item_job: None,
            image_job: None,
        }
    }

    fn search(&mut self) {
        let query = self.query.trim().to_string();
        if query.is_empty() {
            return;
        }
        self.loading = true;
        self.profile = None;
        self.selected = None;
        self.tab_items.clear();
        self.tab_loaded = false;
        self.blocked_tabs.clear();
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
            crate::api::fetch_item_details(&client, &item)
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
                        // Joueur introuvable : rien ne s'affiche, comme pour
                        // toute information indisponible.
                        Err(_) => {}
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
                Some(Err(_)) => self.selected = None,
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
                        self.blocked_tabs.remove(&self.active_tab);
                    }
                    Err(error) => {
                        // Indisponible : on mémorise l'état pour ne plus
                        // afficher du tout cet onglet.
                        self.tab_state = match error.as_str() {
                            "PRIVE" => State::Private,
                            "BLOQUE" => State::Blocked,
                            _ => State::Blocked,
                        };
                        self.blocked_tabs.insert(self.active_tab);
                    }
                }
                self.tab_loaded = true;
            }
        }
        if self.inventory.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    /// Un onglet sans donnée accessible n'est pas affiché (l'onglet courant
    /// reste visible pour ne pas perdre le fil).
    fn hidden_tab(&self, index: usize) -> bool {
        index != self.active_tab && self.blocked_tabs.contains(&index)
    }

    fn select_tab(&mut self, ctx: &egui::Context, index: usize) {
        self.active_tab = index;
        self.selected = None;
        self.tab_items.clear();
        self.tab_cursor = None;
        self.tab_loaded = false;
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

        // Barre supérieure
        egui::TopBottomPanel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(BG_GLOW)
                    .inner_margin(egui::Margin::symmetric(22, 16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                    ui.painter().circle_filled(mark.center(), 16.0, ACCENT);
                    ui.painter().circle_filled(
                        mark.center() + egui::vec2(6.0, -6.0),
                        7.0,
                        CYAN,
                    );
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Roblox Lookup").size(19.0).strong().color(TEXT));
                        ui.label(
                            RichText::new("profil · inventaire · badges")
                                .size(10.5)
                                .color(MUTED),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let button = egui::Button::new(
                            RichText::new("Rechercher").strong().color(ON_ACCENT).size(13.0),
                        )
                        .fill(ACCENT)
                        .corner_radius(egui::CornerRadius::same(255));
                        if ui.add_sized([120.0, 34.0], button).clicked() && !self.loading {
                            self.search();
                        }
                        let response = ui.add_sized(
                            [340.0, 34.0],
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
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(22)))
            .show(ctx, |ui| {
                if self.loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new("Recherche des informations publiques…").color(MUTED));
                    });
                    ui.add_space(8.0);
                }
                let Some(profile) = self.profile.clone() else {
                    let texture = gradient_texture(ctx);
                    self.hero(ui, &texture);
                    return;
                };

                self.request_images(ctx, &profile);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let texture = gradient_texture(ctx);
                        self.header(ui, &profile, &texture);
                        ui.add_space(14.0);
                        self.stats(ui, &profile);
                        ui.add_space(14.0);
                        if profile.can_view_inventory != Some(false) {
                            self.inventory_card(ui, ctx);
                            ui.add_space(14.0);
                        }

                        let mut cards: Vec<Box<dyn FnOnce(&mut Ui) + '_>> = Vec::new();
                        if profile.can_view_inventory != Some(false) && !profile.limited.is_empty() {
                            cards.push(Box::new(|ui| self.limited_card(ui, &profile)));
                        }
                        if !profile.avatar_assets.is_empty() {
                            cards.push(Box::new(|ui| self.avatar_card(ui, &profile)));
                        }
                        if profile.system_badges_state == State::Ok && !profile.system_badges.is_empty() {
                            cards.push(Box::new(|ui| self.badges_card(ui, &profile)));
                        }
                        if !profile.friends_list.is_empty() {
                            cards.push(Box::new(|ui| self.friends_card(ui, &profile)));
                        }
                        if !profile.groups.is_empty() {
                            cards.push(Box::new(|ui| self.groups_card(ui, &profile)));
                        }
                        if !profile.games.is_empty() {
                            cards.push(Box::new(|ui| self.games_card(ui, "Jeux créés", &profile.games)));
                        }
                        if !profile.favorites.is_empty() {
                            cards.push(Box::new(|ui| self.games_card(ui, "Jeux favoris", &profile.favorites)));
                        }
                        two_columns(ui, cards);

                        if !profile.username_history.is_empty() {
                            ui.add_space(14.0);
                            card(ui, "Anciens pseudos", None, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for name in &profile.username_history {
                                        chip_label(ui, name, TEXT, SURFACE_HI);
                                    }
                                });
                            });
                        }
                        ui.add_space(18.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Données publiques de l'API Roblox.")
                                    .size(10.5)
                                    .color(MUTED),
                            );
                        });
                        ui.add_space(24.0);
                    });
            });

        // Fiche détaillée de l'objet sélectionné (fenêtre flottante).
        if let Some(item) = self.selected.clone() {
            let mut open = true;
            egui::Window::new(item.name.clone())
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(500.0)
                .frame(
                    egui::Frame::window(&ctx.style())
                        .fill(SURFACE)
                        .stroke(egui::Stroke::new(1.0_f32, LINE))
                        .corner_radius(egui::CornerRadius::same(20))
                        .inner_margin(egui::Margin::same(18)),
                )
                .show(ctx, |ui| self.item_sheet(ui, &item));
            if !open {
                self.selected = None;
            }
        }
    }
}

impl App {
    /// Écran d'accueil : bannière dégradée + suggestions cliquables.
    fn hero(&mut self, ui: &mut Ui, texture: &egui::TextureHandle) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 180.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, egui::CornerRadius::same(26), BG_GLOW);
        ui.painter().image(
            texture.id(),
            egui::Rect::from_min_max(
                rect.left_top() + egui::vec2(0.0, 96.0),
                rect.right_bottom(),
            ),
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::from_white_alpha(38),
        );
        ui.painter().text(
            rect.left_top() + egui::vec2(28.0, 30.0),
            egui::Align2::LEFT_TOP,
            "Explore un profil Roblox",
            egui::FontId::proportional(30.0),
            TEXT,
        );
        ui.painter().text(
            rect.left_top() + egui::vec2(28.0, 74.0),
            egui::Align2::LEFT_TOP,
            "Profil, groupes, badges, avatar et inventaire détaillé — en un clin d'œil.",
            egui::FontId::proportional(13.5),
            MUTED,
        );

        ui.add_space(26.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Essayer").size(12.0).strong().color(MUTED));
            for suggestion in ["EThaNN14460", "1722446214"] {
                if chip(ui, suggestion, false).clicked() {
                    self.query = suggestion.to_string();
                    self.search();
                }
            }
        });
    }

    /// En-tête du profil : bannière dégradée, avatar, identité et lien.
    fn header(&self, ui: &mut Ui, profile: &Profile, texture: &egui::TextureHandle) {
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(egui::Stroke::new(1.0_f32, LINE))
            .corner_radius(egui::CornerRadius::same(24))
            .inner_margin(egui::Margin::same(0))
            .show(ui, |ui| {
                // Bandeau dégradé
                let width = ui.available_width();
                let (band, _) = ui.allocate_exact_size(egui::vec2(width, 96.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    band,
                    egui::CornerRadius {
                        nw: 24,
                        ne: 24,
                        sw: 0,
                        se: 0,
                    },
                    Color32::from_rgb(26, 22, 60),
                );
                ui.painter().image(
                    texture.id(),
                    band,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::from_white_alpha(200),
                );

                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(20, 0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // Avatar remonté sur le bandeau
                            let avatar_size = 116.0;
                            let (slot, _) = ui.allocate_exact_size(
                                egui::vec2(avatar_size, avatar_size),
                                egui::Sense::hover(),
                            );
                            let avatar = slot.translate(egui::vec2(0.0, -42.0));
                            ui.painter().rect_filled(
                                avatar.expand(3.0),
                                egui::CornerRadius::same(20),
                                SURFACE,
                            );
                            ui.painter().rect_filled(
                                avatar,
                                egui::CornerRadius::same(18),
                                Color32::from_rgb(14, 16, 32),
                            );
                            if let Some(texture) = &self.avatar_texture {
                                ui.painter().image(
                                    texture.id(),
                                    avatar,
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                            ui.add_space(16.0);
                            ui.vertical(|ui| {
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&profile.display_name)
                                            .size(26.0)
                                            .strong()
                                            .color(TEXT),
                                    );
                                    if profile.verified {
                                        ui.label(RichText::new("✔").color(CYAN).size(16.0));
                                    }
                                    if profile.banned {
                                        chip_label(ui, "BANNI", RED, Color32::from_rgb(60, 26, 34));
                                    }
                                    if !profile.avatar_type.is_empty() {
                                        chip_label(ui, &profile.avatar_type, MUTED, SURFACE_HI);
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!("@{}", profile.name))
                                            .size(13.0)
                                            .color(ACCENT_SOFT),
                                    );
                                    ui.label(RichText::new("·").color(MUTED));
                                    ui.label(
                                        RichText::new(format!("ID {}", profile.id))
                                            .size(12.5)
                                            .color(MUTED),
                                    );
                                    ui.label(RichText::new("·").color(MUTED));
                                    ui.label(
                                        RichText::new(format!("membre depuis le {}", fmt_date(&profile.created)))
                                            .size(12.5)
                                            .color(MUTED),
                                    );
                                    if let Some(days) = days_since(&profile.created) {
                                        ui.label(
                                            RichText::new(format!(
                                                "({} ans, {} mois)",
                                                days / 365,
                                                (days % 365) / 30
                                            ))
                                            .size(12.5)
                                            .color(MUTED),
                                        );
                                    }
                                });
                                if !profile.description.trim().is_empty() {
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(profile.description.trim())
                                            .size(13.0)
                                            .color(TEXT),
                                    );
                                }
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.hyperlink_to(
                                        "Ouvrir sur Roblox ↗",
                                        format!("https://www.roblox.com/users/{}/profile", profile.id),
                                    );
                                });
                            });
                        });
                    });
                ui.add_space(6.0);
            });
    }

    /// Statistiques : on n'affiche que celles que Roblox a bien renvoyées.
    fn stats(&self, ui: &mut Ui, profile: &Profile) {
        let mut tiles: Vec<(&str, String, Color32)> = Vec::new();
        if let Some(friends) = profile.friends {
            tiles.push(("Amis", friends.to_string(), ACCENT_SOFT));
        }
        if let Some(followers) = profile.followers {
            tiles.push(("Followers", followers.to_string(), CYAN));
        }
        if let Some(followings) = profile.followings {
            tiles.push(("Suivis", followings.to_string(), PINK));
        }
        if let Some(days) = days_since(&profile.created) {
            tiles.push(("Ancienneté", format!("{} ans", days / 365), AMBER));
        }
        match profile.can_view_inventory {
            Some(true) => tiles.push(("Inventaire", "Public".to_string(), GREEN)),
            Some(false) => tiles.push(("Inventaire", "Privé".to_string(), AMBER)),
            None => {}
        }
        if tiles.is_empty() {
            return;
        }
        let columns = tiles.len().min(5);
        ui.columns(columns, |columns| {
            for (index, (label, value, color)) in tiles.iter().enumerate() {
                // si plus de tuiles que de colonnes, on continue en colonne
                stat(&mut columns[index % columns], label, value.clone(), *color);
            }
        });
    }

    fn inventory_card(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(egui::Stroke::new(1.0_f32, LINE))
            .corner_radius(egui::CornerRadius::same(22))
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(3.0, 18.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, egui::CornerRadius::same(2), CYAN);
                    ui.label(RichText::new("Inventaire").strong().size(16.0).color(TEXT));
                    chip_label(ui, TABS[self.active_tab].1, CYAN, SURFACE_HI);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("sort")
                            .selected_text(SORTS[self.sort])
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                for (index, label) in SORTS.iter().enumerate() {
                                    ui.selectable_value(&mut self.sort, index, *label);
                                }
                            });
                        ui.label(RichText::new("Tri").size(11.0).color(MUTED));
                    });
                });

                ui.add_space(12.0);
                egui::ScrollArea::horizontal().id_salt("tabs").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (index, (_, label)) in TABS.iter().enumerate() {
                            // Les onglets sans aucune donnée accessible sont
                            // simplement absents de la liste.
                            if self.hidden_tab(index) {
                                continue;
                            }
                            if chip(ui, label, index == self.active_tab).clicked() {
                                let ctx = ctx.clone();
                                self.select_tab(&ctx, index);
                            }
                        }
                    });
                });
                ui.add_space(14.0);

                if self.tab_state != State::Ok {
                    return;
                }
                if !self.tab_loaded {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new("Chargement de la catégorie…").color(MUTED));
                    });
                    return;
                }

                let mut items = self.tab_items.clone();
                sort_items(&mut items, self.sort);

                if items.is_empty() {
                    ui.label(RichText::new("Aucun objet dans cette catégorie.").color(MUTED).size(13.0));
                    return;
                }

                let limited = items.iter().filter(|i| i.limited).count();
                ui.horizontal(|ui| {
                    chip_label(
                        ui,
                        &format!("{} objets", items.len()),
                        TEXT,
                        SURFACE_HI,
                    );
                    if limited > 0 {
                        chip_label(ui, &format!("{limited} limités"), AMBER, SURFACE_HI);
                    }
                    ui.label(
                        RichText::new("· clique sur un objet pour sa fiche")
                            .size(11.0)
                            .color(MUTED),
                    );
                });
                ui.add_space(10.0);

                let columns = (ui.available_width() / 96.0).floor().max(3.0) as usize;
                if let Some(index) = item_grid(ui, &items, &self.item_textures, columns, 270.0) {
                    let item = items[index].clone();
                    self.open_item(item);
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if self.tab_cursor.is_some() {
                        let button = egui::Button::new(
                            RichText::new("Charger plus").size(12.5).color(TEXT),
                        )
                        .fill(SURFACE_HI)
                        .corner_radius(egui::CornerRadius::same(255));
                        if ui.add(button).clicked() {
                            self.load_more(ctx);
                        }
                    }
                    if self.inventory.busy {
                        ui.spinner();
                    }
                });
            });
    }

    fn limited_card(&self, ui: &mut Ui, profile: &Profile) {
        if profile.limited.is_empty() {
            return;
        }
        card(ui, "Objets Limited", Some(format!("{} R$ de RAP", profile.total_rap)), |ui| {
            egui::ScrollArea::vertical().max_height(220.0).id_salt("limited").show(ui, |ui| {
                for item in &profile.limited {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&item.name).size(12.0).color(TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let serial = item.serial.map(|n| format!("#{n} · ")).unwrap_or_default();
                            let price = item.rap.map(|n| format!("{n} R$")).unwrap_or_default();
                            let detail = format!("{serial}{price}");
                            if !detail.is_empty() {
                                ui.label(RichText::new(detail).size(11.0).color(MUTED));
                            }
                        });
                    });
                }
            });
        });
    }

    fn avatar_card(&self, ui: &mut Ui, profile: &Profile) {
        if profile.avatar_assets.is_empty() {
            return;
        }
        let badge = if profile.avatar_type.is_empty() {
            None
        } else {
            Some(format!("Type {}", profile.avatar_type))
        };
        card(ui, "Avatar actuel", badge, |ui| {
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
    /// L'API des badges système renvoie 404 depuis le retrait des badges de
    /// profil (10/02/2026) : on n'affiche donc plus d'encart « information
    /// indisponible », mais directement les badges retrouvés via les épingles
    /// d'avatar. Si aucune épingle n'est lisible, la carte n'existe pas.
    fn badges_card(&self, ui: &mut Ui, profile: &Profile) {
        if profile.system_badges_state != State::Ok || profile.system_badges.is_empty() {
            return;
        }
        card(ui, "Badges Roblox officiels", None, |ui| {
            for badge in &profile.system_badges {
                egui::Frame::new()
                    .fill(SURFACE_HI)
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin::symmetric(12, 8))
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

    fn friends_card(&self, ui: &mut Ui, profile: &Profile) {
        if profile.friends_list.is_empty() {
            return;
        }
        card(ui, "Amis", profile.friends.map(|n| format!("{n} au total")), |ui| {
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
        if profile.groups.is_empty() {
            return;
        }
        card(ui, "Groupes", Some(format!("{} groupes", profile.groups.len())), |ui| {
            egui::ScrollArea::vertical().max_height(220.0).id_salt("groups").show(ui, |ui| {
                for Group { name, role, members, verified, .. } in &profile.groups {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(name).size(12.0).color(ACCENT_SOFT));
                        if *verified {
                            ui.label(RichText::new("✔").size(10.0).color(ACCENT_SOFT));
                        }
                        let detail = match (role.is_empty(), *members) {
                            (false, 0) => role.clone(),
                            (false, members) => format!("{role} · {members} membres"),
                            (true, 0) => String::new(),
                            (true, members) => format!("{members} membres"),
                        };
                        if !detail.is_empty() {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(detail).size(11.0).color(MUTED));
                            });
                        }
                    });
                }
            });
        });
    }

    fn games_card(&self, ui: &mut Ui, title: &str, games: &[Game]) {
        if games.is_empty() {
            return;
        }
        card(ui, title, None, |ui| {
            egui::ScrollArea::vertical().max_height(200.0).id_salt(title).show(ui, |ui| {
                for game in games {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&game.name).size(12.0).color(ACCENT_SOFT));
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
            thumbnail(ui, texture, egui::vec2(104.0, 104.0), "");
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(&item.name).size(19.0).strong().color(TEXT));
                ui.horizontal_wrapped(|ui| {
                    if !item.asset_type.is_empty() {
                        chip_label(ui, &item.asset_type, MUTED, SURFACE_HI);
                    }
                    if item.limited_unique {
                        chip_label(ui, "Limited Unique", AMBER, SURFACE_HI);
                    } else if item.limited {
                        chip_label(ui, "Limited", ACCENT_SOFT, SURFACE_HI);
                    }
                    if item.for_sale {
                        chip_label(ui, "En vente", GREEN, SURFACE_HI);
                    }
                });
            });
        });

        ui.add_space(10.0);
        if !item.detailed {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Chargement de la fiche…").size(12.0).color(MUTED));
            });
            return;
        }

        if let Some(description) = item.description.as_deref().filter(|d| !d.trim().is_empty()) {
            ui.label(RichText::new(description).size(12.5).color(TEXT));
            ui.add_space(10.0);
        }

        egui::Frame::new()
            .fill(SURFACE)
            .stroke(egui::Stroke::new(1.0_f32, LINE))
            .corner_radius(egui::CornerRadius::same(14))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                egui::Grid::new("item-fields")
                    .num_columns(2)
                    .spacing([18.0, 6.0])
                    .show(ui, |ui| {
                        let mut row = |label: &str, value: String| {
                            ui.label(RichText::new(label).size(11.0).color(MUTED));
                            ui.label(RichText::new(value).size(12.0).color(TEXT));
                            ui.end_row();
                        };
                        if let Some(creator) = &item.creator {
                            let suffix = if item.creator_verified { " ✔" } else { "" };
                            let kind = match item.creator_kind.as_deref() {
                                Some("Group") => " (groupe)",
                                _ => "",
                            };
                            row("Créateur", format!("{creator}{kind}{suffix}"));
                        }
                        if let Some(price) = match (item.rap, item.price) {
                            (Some(rap), _) => Some(format!("{rap} R$ (RAP)")),
                            (None, Some(price)) => Some(format!("{price} R$")),
                            _ => None,
                        } {
                            row("Prix", price);
                        }
                        if let Some(sales) = item.sales {
                            row("Ventes", sales.to_string());
                        }
                        if let Some(quantity) = item.total_quantity.filter(|q| *q > 0) {
                            row("Quantité", format!("{quantity} exemplaires"));
                        }
                        if let Some(acquired) = &item.acquired {
                            row("Obtenu", fmt_date(acquired));
                        }
                        if let Some(created) = &item.created {
                            row("Parution", fmt_date(created));
                        }
                    });
            });

        ui.add_space(10.0);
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
