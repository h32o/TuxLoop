//! Application Tuxloop : état principal et configuration des captures.
//! Les commandes sont réparties dans les sous-modules par responsabilité.

use crate::domain::history::Historique;
use crate::domain::model::Document;
use eframe::egui;
use super::etat::Etat;
use super::impression::{CapturePurpose, PrintPageSize, PrintOrientation};
use super::onglets::TabSlot;

mod tabs;
mod document;
mod capture;
mod exports;
mod actions;

/// L'application eframe principale.
pub struct TuxloopApp {
    pub etat: Etat,
    /// Onglets documents (MDI). tabs[active_tab] est un slot « factice » :
    /// l'état vivant de l'onglet actif est dans self.etat/historique/doc_sauvegarde.
    /// Les autres slots contiennent l'état sauvegardé de leur onglet.
    pub(crate) tabs: Vec<TabSlot>,
    pub(crate) active_tab: usize,
    /// Mode capture (débogage) : compteur de frames
    pub(crate) frames_capture: u32,
    /// Historique annuler / refaire (états passés du document)
    pub(crate) historique: Historique,
    /// Copie du document à la fin de la frame précédente (détection des modifications)
    pub(crate) doc_sauvegarde: Document,
    /// Une modification est en cours (geste continu : frappe, glisser-déposer)
    pub(crate) changement_en_cours: bool,
    /// Dernière rectangle de la feuille (pour « Ajuster la vue »)
    pub(crate) dernier_canvas: Option<egui::Rect>,
    /// Ajuste la vue au premier affichage (fichier passé en argument)
    pub ajuster_au_demarrage: bool,
    /// Boîte de confirmation de sortie affichée (modifications non enregistrées)
    pub(crate) confirm_quitter: bool,
    /// Boîte de confirmation de fermeture du document (modifications non enregistrées)
    pub(crate) confirm_fermer: bool,
    /// Boîte « À propos » ouverte
    pub(crate) a_propos_ouvert: bool,
    /// Export image en attente : chemin de destination (capture demandée)
    pub(crate) export_image: Option<std::path::PathBuf>,
    /// Copie d'image dans le presse-papiers en attente (capture demandée)
    pub(crate) copier_image_presse_papiers: bool,
    /// Impression en attente (capture demandée pour génération PDF)
    pub(crate) impression_en_attente: bool,
    /// Boîte de dialogue « Aperçu avant impression » ouverte
    pub(crate) apercu_ouvert: bool,
    /// Page courante dans l'aperçu (0-based)
    pub(crate) apercu_page: usize,
    /// Boîte de dialogue « Configuration d'impression » ouverte
    pub(crate) print_config_ouvert: bool,
    /// Format de page pour l'impression
    pub(crate) print_page_size: PrintPageSize,
    /// Orientation de page
    pub(crate) print_orientation: PrintOrientation,
    /// Marge en millimètres
    pub(crate) print_margin_mm: f32,
    /// Échelle d'impression en pourcentage (100 = taille réelle)
    pub(crate) print_scale_percent: f32,
    /// Image capturée du canvas pour l'aperçu avant impression (rendu réel)
    pub(crate) preview_image: Option<egui::ColorImage>,
    /// Capture d'écran en attente pour l'aperçu (zoom ajusté, screenshot demandé)
    pub(crate) preview_capture_pending: bool,
    /// Zoom sauvegardé avant la capture d'aperçu (restauré après)
    pub(crate) preview_saved_zoom: f32,
    /// Origine sauvegardée avant la capture d'aperçu (restaurée après)
    pub(crate) preview_saved_origine: Option<egui::Pos2>,
    /// Bounds du document au moment de la capture (min_x, min_y, max_x, max_y)
    pub(crate) preview_doc_bounds: Option<(f32, f32, f32, f32)>,
    /// ppp sauvegardé avant un boost de résolution pour capture
    pub(crate) capture_saved_ppp: Option<f32>,
    /// Frame où le screenshot doit être demandé (après re-layout au nouveau ppp)
    pub(crate) capture_request_frame: Option<u32>,
    /// Compteur de frames pour les captures haute résolution
    pub(crate) capture_frame_count: u32,
    /// Étape de la capture haute résolution (0=idle, 1=resize demandé,
    /// 2=vue à ajuster après resize, 3=screenshot à demander)
    pub(crate) capture_step: u8,
    /// Taille de fenêtre sauvegardée avant agrandissement pour capture
    pub(crate) capture_saved_window_size: Option<egui::Vec2>,
    // --- Capture par tuiles (haute résolution) ---
    /// Index de la tuile en cours de capture (0..3 pour une grille 2×2)
    pub(crate) tile_index: usize,
    /// Phase de la tuile courante : 0=panoramik+attente, 1=screenshot demandé,
    /// 2=image reçue et stockée
    pub(crate) tile_phase: u8,
    /// Images des tuiles capturées
    pub(crate) tile_images: Vec<egui::ColorImage>,
    /// Zoom utilisé pour la capture par tuiles
    pub(crate) tile_zoom: f32,
    /// Nombre de tuiles par dimension (2 = grille 2×2)
    pub(crate) tile_grid: usize,
    /// But de la capture par tuiles en cours
    pub(crate) capture_purpose: CapturePurpose,
    /// Message d'erreur d'ouverture de fichier à afficher (None = pas d'erreur)
    pub erreur_ouverture: Option<String>,
    /// Diagnostic d'export LDD refusé ou d'écriture échouée.
    pub(crate) erreur_export: Option<String>,
}

impl Default for TuxloopApp {
    fn default() -> Self {
        Self {
            etat: Etat::default(),
            // Un onglet initial (factice — l'état vivant est dans self.etat)
            tabs: vec![TabSlot::neuf()],
            active_tab: 0,
            frames_capture: 0,
            historique: Historique::nouveau(),
            doc_sauvegarde: Document::neuf(),
            changement_en_cours: false,
            dernier_canvas: None,
            ajuster_au_demarrage: false,
            confirm_quitter: false,
            confirm_fermer: false,
            a_propos_ouvert: false,
            export_image: None,
            copier_image_presse_papiers: false,
            impression_en_attente: false,
            apercu_ouvert: false, // ouvert via preparer_capture_apercu (capture d'abord)
            apercu_page: 0,
            print_config_ouvert: false,
            print_page_size: PrintPageSize::A4,
            print_orientation: PrintOrientation::Portrait,
            print_margin_mm: 10.0,
            print_scale_percent: 100.0,
            preview_image: None,
            preview_capture_pending: false,
            preview_saved_zoom: 1.0,
            preview_saved_origine: None,
            preview_doc_bounds: None,
            capture_saved_ppp: None,
            capture_request_frame: None,
            capture_frame_count: 0,
            capture_step: 0,
            capture_saved_window_size: None,
            tile_index: 0,
            tile_phase: 0,
            tile_images: Vec::new(),
            tile_zoom: 1.0,
            tile_grid: 2,
            capture_purpose: CapturePurpose::Preview,
            erreur_ouverture: None,
            erreur_export: None,
        }
    }
}

