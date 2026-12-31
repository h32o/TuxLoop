//! Coordination des captures différées, par tuiles et de débogage.
//! Extrait de app/update.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use super::super::application::TuxloopApp;
use super::super::impression::CapturePurpose;

impl TuxloopApp {
    pub(crate) fn capture_schedule(&mut self, ctx: &egui::Context) {
        // Compteur de frames pour les captures différées
        self.capture_frame_count += 1;
        // Capture par tuiles : demande le screenshot quand le frame cible arrive
        if let Some(frame_cible) = self.capture_request_frame {
            if self.capture_frame_count >= frame_cible {
                self.capture_request_frame = None;
                if self.preview_capture_pending && self.tile_phase == 0 {
                    self.tile_phase = 1;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                }
                ctx.request_repaint();
            } else {
                ctx.request_repaint();
            }
        }
        // Continue à repeindre pendant la capture par tuiles
        if self.preview_capture_pending {
            ctx.request_repaint();
        }
    }
}

impl TuxloopApp {
    pub(crate) fn auto_preview(&mut self, ctx: &egui::Context) {
        // TUXLOOP_APERCU=1 : déclenche l'aperçu avec capture au premier frame
        // où le canvas est disponible (après ajuster_vue au démarrage).
        if std::env::var("TUXLOOP_APERCU").is_ok()
            && !self.apercu_ouvert
            && !self.preview_capture_pending
            && self.preview_image.is_none()
            && self.dernier_canvas.is_some()
            && !self.ajuster_au_demarrage
        {
            self.preparer_capture_tuiles(ctx, CapturePurpose::Preview);
        }
    }
}

impl TuxloopApp {
    pub(crate) fn capture_events(&mut self, ctx: &egui::Context) {
        // --- Export image : l'événement Screenshot arrive dans une frame suivante ---
        if self.export_image.is_some()
            || self.copier_image_presse_papiers
            || self.impression_en_attente
            || self.preview_capture_pending
        {
            let evenements = ctx.input(|i| i.raw.events.clone());
            for ev in evenements {
                if let egui::Event::Screenshot { image, .. } = ev {
                    if let Some(chemin) = self.export_image.take() {
                        self.ecrire_export_image(ctx, &chemin, &image);
                    }
                    if self.copier_image_presse_papiers {
                        self.copier_image_presse_papiers = false;
                        self.copier_image_vers_presse_papiers(ctx, &image);
                    }
                    if self.impression_en_attente {
                        self.impression_en_attente = false;
                        self.generer_pdf_et_ouvrir(ctx, &image);
                    }
                    if self.preview_capture_pending {
                        // Capture par tuiles : stocke l'image de la tuile courante
                        // et passe à la suivante, ou assemble quand terminé.
                        if let (Some(canvas), Some((min_x, min_y, max_x, max_y))) =
                            (self.dernier_canvas, self.preview_doc_bounds)
                        {
                            let ppp = ctx.pixels_per_point();
                            let zoom = self.etat.zoom;
                            let origine = self.etat.origine.unwrap_or(canvas.min);
                            let g = self.tile_grid as f32;
                            let doc_w = max_x - min_x;
                            let doc_h = max_y - min_y;
                            let idx = self.tile_index;
                            let ti = (idx % self.tile_grid) as f32;
                            let tj = (idx / self.tile_grid) as f32;
                            // Bounds de la tuile courante dans les coords document
                            let tx0 = min_x + ti * doc_w / g;
                            let ty0 = min_y + tj * doc_h / g;
                            let tx1 = min_x + (ti + 1.0) * doc_w / g;
                            let ty1 = min_y + (tj + 1.0) * doc_h / g;
                            // Position écran (pixels) des bounds de la tuile
                            let sx0 = (origine.x + tx0 * zoom) * ppp;
                            let sy0 = (origine.y + ty0 * zoom) * ppp;
                            let sx1 = (origine.x + tx1 * zoom) * ppp;
                            let sy1 = (origine.y + ty1 * zoom) * ppp;
                            let w = image.width() as i64;
                            let h = image.height() as i64;
                            let x0 = (sx0 as i64).max(0).min(w) as usize;
                            let y0 = (sy0 as i64).max(0).min(h) as usize;
                            let x1 = (sx1.ceil() as i64).max(0).min(w) as usize;
                            let y1 = (sy1.ceil() as i64).max(0).min(h) as usize;
                            if x0 < x1 && y0 < y1 {
                                let cw = x1 - x0;
                                let ch = y1 - y0;
                                let mut pixels = Vec::with_capacity(cw * ch);
                                for y in y0..y1 {
                                    for x in x0..x1 {
                                        pixels.push(image.pixels[y * image.width() + x]);
                                    }
                                }
                                self.tile_images.push(egui::ColorImage {
                                    size: [cw, ch],
                                    pixels,
                                });
                                eprintln!(
                                    "tuile {}/{} : {}×{} px",
                                    idx + 1,
                                    self.tile_grid * self.tile_grid,
                                    cw,
                                    ch
                                );
                            }
                        }
                        self.tile_phase = 0;
                        self.tile_index += 1;
                        if self.tile_index < self.tile_grid * self.tile_grid {
                            // Passe à la tuile suivante
                            if let Some(r) = self.dernier_canvas {
                                self.pan_to_tile(r);
                            }
                            self.capture_request_frame = Some(self.capture_frame_count + 2);
                            ctx.request_repaint();
                        } else {
                            // Toutes les tuiles sont capturées : assemble
                            self.preview_capture_pending = false;
                            self.assembler_tuiles();
                            // Restaure la vue sauvegardée
                            self.etat.zoom = self.preview_saved_zoom;
                            self.etat.origine = self.preview_saved_origine;
                            // Dispatch selon le but de la capture
                            let purpose = self.capture_purpose.clone();
                            match purpose {
                                CapturePurpose::Preview => {
                                    self.apercu_ouvert = true;
                                    self.apercu_page = 0;
                                }
                                CapturePurpose::ExportImage(chemin) => {
                                    if let Some(img) = self.preview_image.take() {
                                        self.sauver_image_recadree(&chemin, &img);
                                    }
                                }
                                CapturePurpose::PrintPdf => {
                                    if let Some(img) = self.preview_image.take() {
                                        self.generer_pdf_depuis_image(&img);
                                    }
                                }
                                CapturePurpose::Clipboard => {
                                    if let Some(img) = self.preview_image.take() {
                                        self.copier_image_recadree_presse_papiers(&img);
                                    }
                                }
                            }
                            ctx.request_repaint();
                        }
                    }
                }
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn debug_shot(&mut self, ctx: &egui::Context) {
        // --- Mode capture (débogage) : TUXLOOP_SHOT[=N] → capture à la frame N
        // (5 par défaut) ; un N grand permet de piloter l'UI entre-temps (xdotool) ---
        if let Ok(v) = std::env::var("TUXLOOP_SHOT") {
            let cible: u32 = v.parse().unwrap_or(5).max(2);
            // egui ne repeint que sur événement : forcer des frames continues
            // pour que le compteur avance même sans interaction.
            ctx.request_repaint();
            self.frames_capture += 1;
            if self.frames_capture == cible {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            } else if self.frames_capture > cible {
                // l'événement Screenshot est arrivé entre-temps
                let evenements = ctx.input(|i| i.raw.events.clone());
                for ev in evenements {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        let mut octets = Vec::with_capacity(image.pixels.len() * 4);
                        for px in &image.pixels {
                            let [r, g, b, a] = px.to_array();
                            octets.extend_from_slice(&[r, g, b, a]);
                        }
                        let _ = std::fs::write("/tmp/tuxloop_shot.raw", &octets);
                        let _ = std::fs::write(
                            "/tmp/tuxloop_shot.dim",
                            format!("{} {}", image.width(), image.height()),
                        );
                        println!("capture écrite : {}x{}", image.width(), image.height());
                        std::process::exit(0);
                    }
                }
            }
        }
    }
}

