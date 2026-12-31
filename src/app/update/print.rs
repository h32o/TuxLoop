//! Aperçu avant impression et configuration d'impression.
//! Extrait de app/update.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use super::super::application::TuxloopApp;
use super::super::impression::{CapturePurpose, PrintPageSize, PrintOrientation};

impl TuxloopApp {
    pub(crate) fn print_preview_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte « Aperçu avant impression » ---
        if self.apercu_ouvert {
            let mut ouvert = true;
            egui::Window::new("Aperçu avant impression")
                .collapsible(false)
                .resizable(true)
                .default_size(egui::Vec2::new(500.0, 600.0))
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut ouvert)
                .show(ctx, |ui| {
                    // Calcul des limites du document (bounds réels des boîtes)
                    let mut min_x = f32::INFINITY;
                    let mut min_y = f32::INFINITY;
                    let mut max_x = f32::NEG_INFINITY;
                    let mut max_y = f32::NEG_INFINITY;
                    for e in &self.etat.doc.entites {
                        let b = e.boite(self.etat.voir_types, self.etat.voir_rubriques);
                        min_x = min_x.min(b.x);
                        min_y = min_y.min(b.y);
                        max_x = max_x.max(b.x + b.l);
                        max_y = max_y.max(b.y + b.h);
                    }
                    for a in &self.etat.doc.associations {
                        let b = a.boite();
                        min_x = min_x.min(b.x);
                        min_y = min_y.min(b.y);
                        max_x = max_x.max(b.x + b.l);
                        max_y = max_y.max(b.y + b.h);
                    }
                    if !min_x.is_finite() {
                        ui.label("Document vide — rien à imprimer.");
                        if ui.button("Fermer").clicked() {
                            self.apercu_ouvert = false;
                        }
                        return;
                    }
                    let doc_w = max_x - min_x;
                    let doc_h = max_y - min_y;

                    // Configuration d'impression courante → dimensions page en px (96 DPI)
                    // 1 pt PDF = 1/72 pouce ; à 96 DPI : 1 pt = 96/72 px = 4/3 px
                    let (pt_w, pt_h) = self.print_page_size.dimensions_pt();
                    let (pt_w, pt_h) = match self.print_orientation {
                        PrintOrientation::Portrait => (pt_w, pt_h),
                        PrintOrientation::Paysage => (pt_h, pt_w),
                    };
                    let px_par_pt: f32 = 96.0 / 72.0;
                    let page_w_px: f32 = pt_w as f32 * px_par_pt;
                    let page_h_px: f32 = pt_h as f32 * px_par_pt;
                    let marge_px: f32 = self.print_margin_mm * 96.0 / 25.4;
                    let utile_w = page_w_px - 2.0 * marge_px;
                    let utile_h = page_h_px - 2.0 * marge_px;

                    // Échelle utilisateur : le document est réduit/agrandi avant pagination
                    let echelle = self.print_scale_percent / 100.0;
                    let doc_w_scal = doc_w * echelle;
                    let doc_h_scal = doc_h * echelle;

                    // Pagination : division plafond correcte (pas l'astuce entière sur floats)
                    let nb_colonnes = (doc_w_scal / utile_w).ceil().max(1.0) as usize;
                    let nb_lignes = (doc_h_scal / utile_h).ceil().max(1.0) as usize;
                    let nb_pages = nb_colonnes * nb_lignes;

                    ui.label(format!(
                        "Document : {:.0}×{:.0} px (échelle {:.0}%) — {} page(s) {} ({}×{})",
                        doc_w,
                        doc_h,
                        self.print_scale_percent,
                        nb_pages,
                        self.print_page_size.nom(),
                        nb_colonnes,
                        nb_lignes
                    ));
                    ui.add_space(6.0);

                    // Navigation de pages
                    ui.horizontal(|ui| {
                        if ui.button("◀ Précédente").clicked() && self.apercu_page > 0 {
                            self.apercu_page -= 1;
                        }
                        ui.label(format!("Page {} / {}", self.apercu_page + 1, nb_pages));
                        if ui.button("Suivante ▶").clicked() && self.apercu_page + 1 < nb_pages {
                            self.apercu_page += 1;
                        }
                    });
                    ui.add_space(6.0);

                    // Rendu de la page courante : image réelle capturée du canvas
                    let page = self.apercu_page.min(nb_pages.saturating_sub(1));
                    let col = page % nb_colonnes;
                    let lig = page / nb_colonnes;
                    let preview_w = 380.0f32;
                    let preview_h = preview_w * page_h_px / page_w_px;
                    let (rect, _resp) = ui.allocate_exact_size(
                        egui::Vec2::new(preview_w, preview_h),
                        egui::Sense::hover(),
                    );
                    let painter = ui.painter_at(rect);
                    // Fond de page blanc + bordure
                    painter.rect_filled(rect, 0.0, egui::Color32::WHITE);
                    painter.rect_stroke(rect, 0.0, egui::Stroke::new(1.0, egui::Color32::GRAY));

                    if let Some(img) = &self.preview_image {
                        // Affiche la portion de l'image capturée correspondant à la page.
                        // L'image représente tout le document (min_x..max_x, min_y..max_y).
                        // Coordonnées UV normalisées (0..1) de la page courante (marges incluses).
                        let doc_w_img = (max_x - min_x).max(1.0);
                        let doc_h_img = (max_y - min_y).max(1.0);
                        let u0 = ((col as f32 * utile_w - marge_px) / echelle / doc_w_img)
                            .clamp(0.0, 1.0);
                        let v0 = ((lig as f32 * utile_h - marge_px) / echelle / doc_h_img)
                            .clamp(0.0, 1.0);
                        let u1 = (((col + 1) as f32 * utile_w + marge_px) / echelle / doc_w_img)
                            .clamp(0.0, 1.0);
                        let v1 = (((lig + 1) as f32 * utile_h + marge_px) / echelle / doc_h_img)
                            .clamp(0.0, 1.0);
                        let uv = egui::Rect::from_min_max(egui::pos2(u0, v0), egui::pos2(u1, v1));
                        let texture = ui.ctx().load_texture(
                            "apercu_preview",
                            img.clone(),
                            egui::TextureOptions::LINEAR,
                        );
                        let sized = egui::load::SizedTexture::new(
                            texture.id(),
                            egui::vec2(rect.width(), rect.height()),
                        );
                        painter.image(sized.id, rect, uv, egui::Color32::WHITE);
                    } else {
                        painter.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Capture en cours…",
                            egui::FontId::proportional(14.0),
                            egui::Color32::GRAY,
                        );
                    }

                    // Zone utile (marges) en surimpression
                    let mx = rect.min.x + marge_px * preview_w / page_w_px;
                    let my = rect.min.y + marge_px * preview_h / page_h_px;
                    let mw = utile_w * preview_w / page_w_px;
                    let mh = utile_h * preview_h / page_h_px;
                    painter.rect_stroke(
                        egui::Rect::from_min_size(egui::Pos2::new(mx, my), egui::Vec2::new(mw, mh)),
                        0.0,
                        egui::Stroke::new(0.5, egui::Color32::from_rgb(0xCC, 0xCC, 0xCC)),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("Imprimer (PDF)").clicked() {
                            self.apercu_ouvert = false;
                            self.preparer_capture_tuiles(ctx, CapturePurpose::PrintPdf);
                        }
                        if ui.button("Configuration…").clicked() {
                            self.print_config_ouvert = true;
                        }
                        if ui.button("Fermer").clicked() {
                            self.apercu_ouvert = false;
                        }
                    });
                    ui.label(format!(
                        "Format : {} {} — marge {} mm — échelle {:.0}%",
                        self.print_page_size.nom(),
                        self.print_orientation.nom(),
                        self.print_margin_mm,
                        self.print_scale_percent
                    ));
                });
            if !ouvert {
                self.apercu_ouvert = false;
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn print_config_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte « Configuration d'impression » ---
        if self.print_config_ouvert {
            let mut ouvert = true;
            egui::Window::new("Configuration d'impression")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut ouvert)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Format de page :");
                        egui::ComboBox::from_id_source("print_page_size")
                            .selected_text(self.print_page_size.nom())
                            .show_ui(ui, |ui| {
                                for size in PrintPageSize::TOUS {
                                    ui.selectable_value(
                                        &mut self.print_page_size,
                                        *size,
                                        size.nom(),
                                    );
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Orientation :");
                        for o in PrintOrientation::TOUS {
                            ui.selectable_value(&mut self.print_orientation, *o, o.nom());
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Marge (mm) :");
                        ui.add(
                            egui::DragValue::new(&mut self.print_margin_mm)
                                .speed(1.0)
                                .clamp_range(0.0..=50.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Échelle (%) :");
                        ui.add(
                            egui::DragValue::new(&mut self.print_scale_percent)
                                .speed(5.0)
                                .clamp_range(10.0..=400.0),
                        );
                    });
                    ui.add_space(8.0);
                    // Aperçu des dimensions
                    let (pw, ph) = self.print_page_size.dimensions_pt();
                    let (pw, ph) = match self.print_orientation {
                        PrintOrientation::Portrait => (pw, ph),
                        PrintOrientation::Paysage => (ph, pw),
                    };
                    ui.label(format!(
                        "Page : {:.0} × {:.0} pt ({:.1} × {:.1} cm)",
                        pw,
                        ph,
                        pw / 72.0 * 2.54,
                        ph / 72.0 * 2.54
                    ));
                    ui.add_space(8.0);
                    if ui.button("Fermer").clicked() {
                        self.print_config_ouvert = false;
                    }
                });
            if !ouvert {
                self.print_config_ouvert = false;
            }
        }
    }
}

