//! Boîtes de dialogue : fichiers, confirmation, à propos, grille, erreur,
//! rétroconception et fermeture de document.
//! Extrait de app/update.rs le 2026-12-27 (refactoring SOLID).

use crate::ui::ribbon::ActionRuban;
use eframe::egui;
use super::super::application::TuxloopApp;

impl TuxloopApp {
    pub(crate) fn image_file_dialog(&mut self) {
        // Image recién créée : ouvrir un dialogue pour choisir le fichier image.
        if let Some(image_id) = self.etat.image_chemin_en_attente.take() {
            if let Some(chemin) = rfd::FileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif"])
                .pick_file()
            {
                let chemin_str = chemin.to_string_lossy().to_string();
                for ill in &mut self.etat.doc.illustrations {
                    if let crate::domain::model::Illustration::Image { id, chemin, .. } = ill {
                        if *id == image_id {
                            *chemin = chemin_str.clone();
                            break;
                        }
                    }
                }
                self.etat.sale = true;
            } else {
                // Dialogue annulé : supprimer l'image créée.
                self.etat.doc.illustrations.retain(|ill| {
                    !matches!(ill, crate::domain::model::Illustration::Image { id, .. } if *id == image_id)
                });
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn quit_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte de confirmation de sortie (modifications non enregistrées) ---
        if self.confirm_quitter {
            #[derive(PartialEq)]
            enum Choix {
                Rien,
                Annuler,
                Quitter,
                EnregistrerQuitter,
            }
            let mut choix = Choix::Rien;
            egui::Window::new("Quitter Tuxloop ?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Le document contient des modifications non enregistrées.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Annuler").clicked() {
                            choix = Choix::Annuler;
                        }
                        if ui.button("Quitter sans enregistrer").clicked() {
                            choix = Choix::Quitter;
                        }
                        if ui.button("Enregistrer puis quitter").clicked() {
                            choix = Choix::EnregistrerQuitter;
                        }
                    });
                });
            match choix {
                Choix::Rien => {}
                Choix::Annuler => self.confirm_quitter = false,
                Choix::Quitter => std::process::exit(0),
                Choix::EnregistrerQuitter => {
                    self.traiter_action(ctx, ActionRuban::Enregistrer);
                    self.confirm_quitter = false;
                    if !self.etat.sale {
                        std::process::exit(0);
                    }
                }
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn about_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte « À propos » (IDC_EDIT_A_PROPOS de l'original) ---
        if self.a_propos_ouvert {
            let mut ouvert = true;
            egui::Window::new("À propos de Tuxloop")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut ouvert)
                .show(ctx, |ui| {
                    ui.heading("Tuxloop");
                    ui.add_space(6.0);
                    ui.label("Tuxloop : « Tux » pour Linux, « loop » pour Looping.");
                    ui.label(
                        "Portage Linux de Looping 4.1 (Modélisation Conceptuelle de Données).",
                    );
                    ui.label("Format .loo v51 lu et écrit (rétro-ingénierie), moteur LDD/MLD,");
                    ui.label("héritages X/T/XT, illustrations tracées, édition multi-objets.");
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!("Version {}", crate::build_version::VERSION))
                            .weak(),
                    );
                });
            if !ouvert {
                self.a_propos_ouvert = false;
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn grid_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte de configuration de la grille (DIALOG_123) ---
        if self.etat.grille_config_ouvert {
            let mut ouvert = true;
            egui::Window::new("Grille")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut ouvert)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Espacement de la grille :");
                        let mut g = self.etat.doc.grille as i32;
                        if ui
                            .add(egui::DragValue::new(&mut g).speed(1).clamp_range(1..=200))
                            .changed()
                        {
                            self.etat.doc.grille = g.max(1) as u32;
                        }
                    });
                    ui.add_space(4.0);
                    ui.checkbox(&mut self.etat.grille_visible, "Afficher la grille");
                    ui.checkbox(
                        &mut self.etat.aimantation,
                        "Utiliser la grille (magnétisme)",
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Couleur de la grille :");
                        ui.color_edit_button_srgba(&mut self.etat.grille_couleur);
                    });
                    ui.add_space(8.0);
                    if ui.button("Fermer").clicked() {
                        self.etat.grille_config_ouvert = false;
                    }
                });
            if !ouvert {
                self.etat.grille_config_ouvert = false;
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn open_error_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte d'erreur d'ouverture de fichier ---
        if let Some(msg) = self.erreur_ouverture.clone() {
            let mut ouvert = true;
            egui::Window::new("Erreur d'ouverture")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut ouvert)
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new("Impossible d'ouvrir le fichier.").strong());
                    ui.add_space(6.0);
                    ui.label(&msg);
                    ui.add_space(6.0);
                    ui.label("Vérifiez que le fichier est un .loo valide de Looping.");
                    ui.add_space(8.0);
                    if ui.button("OK").clicked() {
                        self.erreur_ouverture = None;
                    }
                });
            if !ouvert {
                self.erreur_ouverture = None;
            }
        }
        if let Some(msg) = self.erreur_export.clone() {
            let mut ouvert = true;
            egui::Window::new("Export LDD impossible")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut ouvert)
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new("Le script LDD n'a pas été écrit.").strong());
                    ui.add_space(6.0);
                    ui.label(&msg);
                    ui.add_space(8.0);
                    if ui.button("OK").clicked() {
                        self.erreur_export = None;
                    }
                });
            if !ouvert {
                self.erreur_export = None;
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn retro_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte de dialogue rétroconception (depuis SQL) ---
        if self.etat.retro_ouvert {
            let mut ouvert = self.etat.retro_ouvert;
            egui::Window::new("Rétroconception — depuis un script SQL")
                .collapsible(false)
                .resizable(true)
                .default_size(egui::Vec2::new(600.0, 400.0))
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .open(&mut ouvert)
                .show(ctx, |ui| {
                    ui.label("Collez un script SQL (CREATE TABLE ...) pour reconstruire le MCD :");
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.etat.retro_sql)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(10)
                                    .font(egui::TextStyle::Monospace),
                            );
                        });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Charger depuis un fichier…").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("SQL", &["sql", "txt"])
                                .pick_file()
                            {
                                if let Ok(content) = std::fs::read_to_string(&path) {
                                    self.etat.retro_sql = content;
                                }
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Annuler").clicked() {
                                self.etat.retro_ouvert = false;
                            }
                            if ui
                                .add_enabled(
                                    !self.etat.retro_sql.trim().is_empty(),
                                    egui::Button::new("Reconstruire le MCD"),
                                )
                                .clicked()
                            {
                                let script = self.etat.retro_sql.clone();
                                let nouveau = crate::domain::retro::retroconcevoir(&script);
                                // Remplace le document courant
                                self.etat.doc = nouveau;
                                self.etat.selection.effacer();
                                self.etat.sale = true;
                                self.etat.chemin = None;
                                self.etat.retro_ouvert = false;
                            }
                        });
                    });
                });
            if !ouvert {
                self.etat.retro_ouvert = false;
            }
        }
    }
}

impl TuxloopApp {
    pub(crate) fn close_document_dialog(&mut self, ctx: &egui::Context) {
        // --- Boîte de confirmation de fermeture du document ---
        if self.confirm_fermer {
            #[derive(PartialEq)]
            enum ChoixFermer {
                Rien,
                Annuler,
                Fermer,
                EnregistrerFermer,
            }
            let mut choix = ChoixFermer::Rien;
            egui::Window::new("Fermer le document ?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Le document contient des modifications non enregistrées.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Annuler").clicked() {
                            choix = ChoixFermer::Annuler;
                        }
                        if ui.button("Fermer sans enregistrer").clicked() {
                            choix = ChoixFermer::Fermer;
                        }
                        if ui.button("Enregistrer puis fermer").clicked() {
                            choix = ChoixFermer::EnregistrerFermer;
                        }
                    });
                });
            match choix {
                ChoixFermer::Rien => {}
                ChoixFermer::Annuler => self.confirm_fermer = false,
                ChoixFermer::Fermer => {
                    self.confirm_fermer = false;
                    self.fermer_document();
                }
                ChoixFermer::EnregistrerFermer => {
                    self.traiter_action(ctx, ActionRuban::Enregistrer);
                    self.confirm_fermer = false;
                    if !self.etat.sale {
                        self.fermer_document();
                    }
                }
            }
        }
    }
}

