//! Capture haute résolution par tuiles, assemblage et zoom centré.
//! Extrait de app/application.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use super::TuxloopApp;
use super::super::impression::CapturePurpose;

impl TuxloopApp {
    /// Prépare la capture haute résolution par tuiles.
    /// Capture une grille 2×2 de tuiles à zoom 2× le zoom « fit », puis
    /// assemble les tuiles en une image 2× plus résolue.
    /// `purpose` détermine l'action après assemblage (aperçu, export, PDF, presse-papiers).
    pub(crate) fn preparer_capture_tuiles(&mut self, ctx: &egui::Context, purpose: CapturePurpose) {
        let Some(r) = self.dernier_canvas else { return };
        let Some(b) = self
            .etat
            .doc
            .bornes(self.etat.voir_types, self.etat.voir_rubriques, self.etat.formalisme)
        else {
            // Document vide : pour l'aperçu, ouvrir directement ; sinon ignorer
            if matches!(purpose, CapturePurpose::Preview) {
                self.apercu_ouvert = true;
                self.apercu_page = 0;
            }
            return;
        };
        self.capture_purpose = purpose;
        // Sauvegarde de la vue courante
        self.preview_saved_zoom = self.etat.zoom;
        self.preview_saved_origine = self.etat.origine;
        self.preview_doc_bounds = Some((b.x, b.y, b.x + b.l, b.y + b.h));
        // Calcule le zoom « fit » puis double pour la capture par tuiles 2×2
        let marge = 20.0;
        let zx = (r.width() - 2.0 * marge) / b.l.max(1.0);
        let zy = (r.height() - 2.0 * marge) / b.h.max(1.0);
        let z_fit = zx.min(zy).clamp(0.02, 8.0);
        self.tile_grid = 2;
        self.tile_zoom = (z_fit * self.tile_grid as f32).clamp(0.02, 8.0);
        self.tile_index = 0;
        self.tile_phase = 0;
        self.tile_images = Vec::new();
        self.preview_image = None;
        self.preview_capture_pending = true;
        // Pan vers la première tuile
        self.pan_to_tile(r);
        // Attend 2 frames pour le rendu, puis demande le screenshot
        self.capture_request_frame = Some(self.capture_frame_count + 2);
        ctx.request_repaint();
    }

    /// Centre le canvas sur la tuile `tile_index` de la grille `tile_grid`×`tile_grid`.
    pub(crate) fn pan_to_tile(&mut self, canvas_rect: egui::Rect) {
        let Some((min_x, min_y, max_x, max_y)) = self.preview_doc_bounds else {
            return;
        };
        let doc_w = max_x - min_x;
        let doc_h = max_y - min_y;
        let g = self.tile_grid as f32;
        let idx = self.tile_index;
        let ti = (idx % self.tile_grid) as f32;
        let tj = (idx / self.tile_grid) as f32;
        // Centre de la tuile dans les coords document
        let tile_cx = min_x + (ti + 0.5) * doc_w / g;
        let tile_cy = min_y + (tj + 0.5) * doc_h / g;
        // Origine pour que le centre de la tuile soit au centre du canvas
        self.etat.zoom = self.tile_zoom;
        self.etat.origine = Some(egui::Pos2::new(
            canvas_rect.center().x - tile_cx * self.tile_zoom,
            canvas_rect.center().y - tile_cy * self.tile_zoom,
        ));
    }

    /// Assemble les tuiles capturées en une seule image haute résolution.
    pub(crate) fn assembler_tuiles(&mut self) {
        if self.tile_images.len() != self.tile_grid * self.tile_grid {
            return;
        }
        let g = self.tile_grid;
        // Dimensions de chaque tuile (toutes identiques en théorie)
        let tw = self.tile_images[0].width();
        let th = self.tile_images[0].height();
        let total_w = tw * g;
        let total_h = th * g;
        let mut pixels = vec![egui::Color32::WHITE; total_w * total_h];
        for idx in 0..self.tile_images.len() {
            let img = &self.tile_images[idx];
            let ti = idx % g;
            let tj = idx / g;
            let ox = ti * tw;
            let oy = tj * th;
            for y in 0..img.height() {
                for x in 0..img.width() {
                    let dst = (oy + y) * total_w + (ox + x);
                    if dst < pixels.len() {
                        pixels[dst] = img.pixels[y * img.width() + x];
                    }
                }
            }
        }
        self.preview_image = Some(egui::ColorImage {
            size: [total_w, total_h],
            pixels,
        });
        eprintln!(
            "aperçu : image assemblée {}×{} px ({}×{} tuiles de {}×{})",
            total_w, total_h, g, g, tw, th
        );
    }

    /// Zoom autour du centre de la feuille (Ctrl + / Ctrl -)
    pub(crate) fn zoom_centre(&mut self, facteur: f32) {
        let z2 = (self.etat.zoom * facteur).clamp(0.05, 8.0);
        if let Some(r) = self.dernier_canvas {
            let c = r.center();
            let o = self.etat.origine.get_or_insert(r.min);
            let d = egui::Pos2::new(
                (c.x - o.x) / self.etat.zoom.max(0.05),
                (c.y - o.y) / self.etat.zoom.max(0.05),
            );
            self.etat.origine = Some(egui::Pos2::new(c.x - d.x * z2, c.y - d.y * z2));
        }
        self.etat.zoom = z2;
    }
}
