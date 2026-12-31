//! Thème et panneaux principaux : ruban, barre d'état, volets et canvas.
//! Extrait de app/update.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::Outil;
use eframe::egui;
use super::super::application::TuxloopApp;

impl TuxloopApp {
    pub(crate) fn apply_theme(&self, ctx: &egui::Context) {
        // Thème egui selon le mode choisi (les panneaux suivent)
        ctx.set_visuals(if self.etat.sombre {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
    }
}

impl TuxloopApp {
    pub(crate) fn draw_ribbon(&mut self, ctx: &egui::Context) {
        // Ruban en haut (crée son propre panneau ; actions traitées ici)
        if let Some(action) = crate::ui::ribbon::dessine(ctx, &mut self.etat) {
            self.traiter_action(ctx, action);
        }
    }
}

impl TuxloopApp {
    pub(crate) fn draw_status_bar(&self, ctx: &egui::Context) {
        // Barre d'état en bas : indication contextuelle pas-à-pas
        egui::TopBottomPanel::bottom("barre_etat").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let outil_nom = match self.etat.outil {
                    Outil::Selection => "Sélection",
                    Outil::Entite => "Entité",
                    Outil::Association => "Association",
                    Outil::Heritage => "Héritage",
                    Outil::Lien => "Lien",
                    Outil::Cassure => "Cassure",
                    Outil::Texte => "Texte",
                    Outil::Ligne => "Ligne",
                    Outil::Fleche => "Flèche",
                    Outil::Rectangle => "Rectangle",
                    Outil::Ellipse => "Ellipse",
                    Outil::Crayon => "Crayon",
                    Outil::Image => "Image",
                    Outil::Prof => "Prof",
                    Outil::Contrainte => "Contrainte",
                    Outil::Regle => "Règle",
                };
                ui.label(egui::RichText::new(format!("Outil : {outil_nom}")).strong());
                ui.separator();
                ui.label(self.etat.indication());
                if !self.etat.selection.vide() {
                    ui.separator();
                    ui.label(format!("{} objet(s) sélectionné(s)", self.etat.selection.len()));
                }
                ui.separator();
                let mut txt = String::from(
                    "Ctrl+Z annuler · Ctrl+Y refaire · Ctrl+roulette zoom · roulette / milieu / flèches : déplacer",
                );
                if self.etat.sale {
                    txt = format!("● non enregistré — {txt}");
                }
                ui.label(egui::RichText::new(txt).weak());
            });
        });
    }
}

impl TuxloopApp {
    pub(crate) fn draw_panes(&mut self, ctx: &egui::Context) {
        // Volet propriétés à droite (propriétés de la sélection + script LDD)
        egui::SidePanel::right("volet_proprietes")
            .min_width(280.0)
            .show(ctx, |ui| {
                crate::ui::panes::dessine(ui, &mut self.etat);
            });

        // Panneau du bas : MLD textuel (case « MLD textuel » du ruban),
        // comme le panneau « MLD » docké en bas de l'original
        if self.etat.voir_section_mld {
            egui::TopBottomPanel::bottom("volet_mld")
                .min_height(110.0)
                .default_height(170.0)
                .show(ctx, |ui| {
                    crate::ui::panes::dessine_mld(ui, &mut self.etat);
                });
        }
    }
}

impl TuxloopApp {
    pub(crate) fn draw_center(&mut self, ctx: &egui::Context) {
        // Feuille de dessin au centre (infinie mais confinée à ce panneau)
        // Barre d'onglets MDI au-dessus du canvas (comme l'original MFC tabbed MDI)
        let res = egui::CentralPanel::default().show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            // --- Barre d'onglets documents ---
            if self.tabs.len() > 1 || self.etat.chemin.is_some() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for i in 0..self.tabs.len() {
                        let titre = self.tab_title(i);
                        let est_actif = i == self.active_tab;
                        let label = if est_actif {
                            egui::RichText::new(&titre).strong()
                        } else {
                            egui::RichText::new(&titre)
                        };
                        let btn = ui.add(
                            egui::Button::new(label)
                                .fill(if est_actif {
                                    ui.visuals().selection.bg_fill.linear_multiply(0.3)
                                } else {
                                    egui::Color32::TRANSPARENT
                                })
                                .small(),
                        );
                        if btn.clicked() {
                            self.switch_tab(i);
                        }
                        // Bouton fermer sur l'onglet actif ou au survol
                        if est_actif && self.tabs.len() > 1 {
                            if ui.small_button("×").clicked() {
                                if self.etat.sale {
                                    self.confirm_fermer = true;
                                } else {
                                    self.close_tab(i);
                                }
                            }
                        }
                    }
                    // Bouton « + » pour nouvel onglet
                    if ui.small_button("+").clicked() {
                        self.new_tab();
                    }
                });
                ui.separator();
            }
            // --- Canvas ---
            crate::ui::canvas::dessine(ui, &mut self.etat)
        });
        self.dernier_canvas = Some(res.inner.rect);
        if res.inner.modifie {
            self.etat.sale = true;
        }
    }
}

