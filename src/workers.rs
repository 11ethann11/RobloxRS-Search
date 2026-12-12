//! Tâches de fond : réseau Roblox et téléchargement d'images.
//!
//! L'interface ne fait jamais d'appel réseau elle-même : tout passe par des
//! threads, sinon la fenêtre se figerait pendant les requêtes.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use eframe::egui;
use reqwest::blocking::Client;

use crate::api::{self, InventoryPage};

/// Résultat typé d'une tâche lancée en arrière-plan.
pub type JobResult<T> = Result<T, String>;

pub struct Job<T> {
    rx: Receiver<JobResult<T>>,
}

impl<T: Send + 'static> Job<T> {
    /// Lance `f` dans un thread avec un client HTTP dédié.
    pub fn spawn(f: impl FnOnce(Client) -> JobResult<T> + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let client = api::client();
            let _ = tx.send(f(client));
        });
        Self { rx }
    }

    /// Renvoie le résultat s'il est prêt (`None` sinon).
    pub fn poll(&self) -> Option<JobResult<T>> {
        self.rx.try_recv().ok()
    }
}

/// Chargeur d'inventaire : une requête à la fois, plus un second thread pour
/// les miniatures (hors du thread graphique).
pub struct InventoryWorker {
    tx: Sender<Request>,
    tx_image: Sender<(u64, String, egui::Context)>,
    rx_image: Receiver<(u64, Vec<u8>, [usize; 2], egui::Context)>,
    pending: Option<Receiver<JobResult<InventoryPage>>>,
    result: Option<JobResult<InventoryPage>>,
    /// Une requête d'inventaire est en cours.
    pub busy: bool,
    /// Un nouveau résultat attend d'être consommé par l'interface.
    pub dirty: bool,
}

struct Request {
    user_id: u64,
    asset_type: String,
    cursor: Option<String>,
    tx: Sender<JobResult<InventoryPage>>,
}

impl InventoryWorker {
    pub fn new() -> Self {
        // Thread « inventaire »
        let (tx, rx) = mpsc::channel::<Request>();
        thread::spawn(move || {
            let client = api::client();
            while let Ok(request) = rx.recv() {
                let result = api::fetch_inventory(
                    &client,
                    request.user_id,
                    &request.asset_type,
                    request.cursor.as_deref(),
                );
                let _ = request.tx.send(result);
            }
        });

        // Thread « miniatures »
        let (tx_image, rx_image_request) = mpsc::channel::<(u64, String, egui::Context)>();
        let (tx_done, rx_image) = mpsc::channel::<(u64, Vec<u8>, [usize; 2], egui::Context)>();
        thread::spawn(move || {
            let client = api::client();
            while let Ok((asset_id, url, ctx)) = rx_image_request.recv() {
                if let Ok((pixels, size)) = api::download_image(&client, &url) {
                    let _ = tx_done.send((asset_id, pixels, size, ctx));
                }
            }
        });

        Self {
            tx,
            tx_image,
            rx_image,
            pending: None,
            result: None,
            busy: false,
            dirty: false,
        }
    }

    /// Demande une page d'inventaire (`cursor = None` pour la première page).
    pub fn load(&mut self, user_id: u64, asset_type: &str, cursor: Option<String>) {
        let (tx, rx) = mpsc::channel();
        let sent = self.tx.send(Request {
            user_id,
            asset_type: asset_type.to_string(),
            cursor,
            tx,
        });
        if sent.is_ok() {
            self.pending = Some(rx);
            self.busy = true;
            self.dirty = false;
        }
    }

    /// Vérifie si la page demandée est arrivée.
    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(page) => {
                    self.result = Some(page);
                    self.pending = None;
                    self.busy = false;
                    self.dirty = true;
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.result = Some(Err("Connexion interrompue.".into()));
                    self.pending = None;
                    self.busy = false;
                    self.dirty = true;
                    ctx.request_repaint();
                }
            }
        }
    }

    pub fn take_result(&mut self) -> Option<JobResult<InventoryPage>> {
        self.result.take()
    }

    /// Demande le téléchargement d'un lot de miniatures.
    pub fn request_images(&mut self, items: Vec<(u64, String)>, ctx: egui::Context) {
        for (asset_id, url) in items {
            let _ = self.tx_image.send((asset_id, url, ctx.clone()));
        }
    }

    /// Récupère les miniatures prêtes à afficher.
    pub fn take_images(&mut self) -> Vec<(u64, Vec<u8>, [usize; 2])> {
        let mut done = Vec::new();
        while let Ok((asset_id, pixels, size, ctx)) = self.rx_image.try_recv() {
            done.push((asset_id, pixels, size));
            ctx.request_repaint();
        }
        done
    }
}
