//! Disposition principale du ruban et groupes d'outils.
//! Extrait de ui/ribbon.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::{Alignement, OrdreZ, Outil};
use eframe::egui;
use egui::{Color32, RichText, Vec2};
use super::ActionRuban;
use super::ACCENT;
use super::widgets::*;
use super::icons::*;

/// Dessine le ruban complet. Renvoie l'action demandée par l'utilisateur.
pub fn dessine(ctx: &egui::Context, etat: &mut crate::app::Etat) -> Option<ActionRuban> {
    let mut action = None;
    let pal = crate::ui::theme::palette(etat.sombre);
    egui::TopBottomPanel::top("ruban")
        .frame(egui::Frame::none().fill(pal.ruban_fond))
        .show(ctx, |ui| {
        // --- ligne des onglets ---
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            let bouton_fichier = ui.add(egui::Button::new(RichText::new("Fichier").strong())
                .fill(ACCENT).min_size(Vec2::new(70.0, 22.0)));
            if bouton_fichier.clicked() {
                etat.menu_fichier_ouvert = !etat.menu_fichier_ouvert;
            }
            ui.separator();
            let accueil = ui.selectable_label(etat.onglet == 0, "Accueil");
            if accueil.clicked() { etat.onglet = 0; }
            // ancré à droite : zoom courant + sélecteur de style (comme l'original,
            // qui place « Style : » à l'extrémité droite de son ruban)
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_source("selecteur_style")
                    .selected_text(if etat.sombre { "Sombre" } else { "Clair" })
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(!etat.sombre, "Clair").clicked() {
                            action = Some(ActionRuban::Theme(false));
                        }
                        if ui.selectable_label(etat.sombre, "Sombre").clicked() {
                            action = Some(ActionRuban::Theme(true));
                        }
                    });
                ui.label("Style :");
                ui.add_space(16.0);
                ui.label(format!("Zoom : {} %", (etat.zoom * 100.0).round() as i32));
            });
        });
        ui.add_space(2.0);

        // --- menu Fichier déroulant ---
        if etat.menu_fichier_ouvert {
            egui::Area::new(egui::Id::new("menu_fichier"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(4.0, 26.0))
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_min_width(220.0);
                        for (texte, act) in [
                            ("Nouveau\tCtrl+N", ActionRuban::Nouveau),
                            ("Ouvrir…\tCtrl+O", ActionRuban::Ouvrir),
                            ("Enregistrer\tCtrl+S", ActionRuban::Enregistrer),
                            ("Enregistrer sous…\tCtrl+Maj+S", ActionRuban::EnregistrerSous),
                            ("Fermer\tCtrl+W", ActionRuban::Fermer),
                            ("Annuler\tCtrl+Z", ActionRuban::Annuler),
                            ("Refaire\tCtrl+Y", ActionRuban::Refaire),
                            ("Ajuster la vue\tCtrl+0", ActionRuban::Ajuster),
                            ("Exporter le script LDD…", ActionRuban::ExporterLdd),
                            ("MLD textuel au format XML…", ActionRuban::ExporterMldXml),
                            ("Rétroconception (depuis SQL)…", ActionRuban::Retroconception),
                            ("Modèle graphique au format image…", ActionRuban::ExporterImage),
                            ("Copier l'image dans le presse-papiers", ActionRuban::CopierImage),
                            ("Aperçu avant impression…", ActionRuban::Apercu),
                            ("Imprimer…\tCtrl+P", ActionRuban::Imprimer),
                            ("Imprimer rapidement", ActionRuban::ImprimerRapide),
                            ("À propos", ActionRuban::APropos),
                            ("Quitter", ActionRuban::Quitter),
                        ] {
                            if ui.add(egui::Button::new(texte).min_size(Vec2::new(200.0, 22.0))).clicked() {
                                action = Some(act);
                                etat.menu_fichier_ouvert = false;
                            }
                        }
                    });
                });
        }

        // --- UNE SEULE ligne de groupes, dans l'ordre de l'original :
        // Formalisme | Affichage | Pointeur | MCD | Illustration | Edition |
        // Fenêtres | Propriétés. Compacte en hauteur (la feuille MCD garde de
        // la place) et large horizontalement. Aucun libellé ne s'enroule :
        // quand la largeur manque, les derniers groupes sont rognés à droite
        // (comme l'original) au lieu de se déformer en colonnes hautes.
        let mut titres: Vec<(String, Color32, f32)> = Vec::new();
        ui.horizontal(|ui| {
            ui.style_mut().wrap = Some(false);
                // Formalisme (groupe de l'original : MCD / MLD / UML)
                // Chaque bouton a sa flèche triangulaire qui ouvre le menu des modes,
                // comme les dropdowns de l'original (ID 33180/33148) — une seule
                // ligne pour ne pas manger la hauteur du ruban. Le triangle est
                // dessiné au painter : le glyphe « ▼ » est absent de la police
                // embarquée (tofu). REA 2026-12-27 : rea-formalism-modes-findings.md
                panneau(ui, "Formalisme", pal.titre_panneau, &mut titres, |ui| {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(
                            etat.formalisme == crate::domain::model::Formalisme::Mcd,
                            "MCD").on_hover_text("Formalisme Merise MCD (entités/associations)").clicked() {
                            action = Some(ActionRuban::Formalisme(crate::domain::model::Formalisme::Mcd));
                        }
                        // Dropdown mode MCD : Standard / Flèche pour DF / Asso simplifiée (blob+0x454)
                        let txt_mcd = match etat.doc.mode_mcd {
                            1 => "Flèche DF",
                            2 => "Asso simplifiée",
                            _ => "Standard",
                        };
                        let popup_mcd = ui.make_persistent_id("popup_mode_mcd");
                        let btn_mcd = bouton_triangle_bas(ui, popup_mcd, &format!("Mode MCD : {txt_mcd}"));
                        egui::containers::popup::popup_below_widget(ui, popup_mcd, &btn_mcd, |ui| {
                            ui.set_min_width(150.0);
                            if ui.selectable_label(etat.doc.mode_mcd == 0, "Standard").clicked() {
                                action = Some(ActionRuban::ModeMcd(0));
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            if ui.selectable_label(etat.doc.mode_mcd == 1, "Flèche pour DF").clicked() {
                                action = Some(ActionRuban::ModeMcd(1));
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            if ui.selectable_label(etat.doc.mode_mcd == 2, "Asso simplifiée").clicked() {
                                action = Some(ActionRuban::ModeMcd(2));
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        });
                        if ui.selectable_label(
                            etat.formalisme == crate::domain::model::Formalisme::Mld,
                            "MLD").on_hover_text("Formalisme MLD : présent dans l'original, pas encore implémenté dans le port").clicked() {
                            action = Some(ActionRuban::Formalisme(crate::domain::model::Formalisme::Mld));
                        }
                        if ui.selectable_label(
                            etat.formalisme == crate::domain::model::Formalisme::Uml,
                            "UML").on_hover_text("Formalisme UML (classes, multiplicités, généralisation)").clicked() {
                            action = Some(ActionRuban::Formalisme(crate::domain::model::Formalisme::Uml));
                        }
                        // Dropdown mode UML : Standard / Simplifié (blob+0x714)
                        let txt_uml = if etat.doc.mode_uml == 1 { "Simplifié" } else { "Standard" };
                        let popup_uml = ui.make_persistent_id("popup_mode_uml");
                        let btn_uml = bouton_triangle_bas(ui, popup_uml, &format!("Mode UML : {txt_uml}"));
                        egui::containers::popup::popup_below_widget(ui, popup_uml, &btn_uml, |ui| {
                            ui.set_min_width(150.0);
                            if ui.selectable_label(etat.doc.mode_uml == 0, "Standard").clicked() {
                                action = Some(ActionRuban::ModeUml(0));
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            if ui.selectable_label(etat.doc.mode_uml == 1, "Simplifié").clicked() {
                                action = Some(ActionRuban::ModeUml(1));
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        });
                    });
                });
                sep(ui);
                // Affichage (zoom + cases, comme le groupe « Affichage » de l'original)
                panneau(ui, "Affichage", pal.titre_panneau, &mut titres, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("Zoom :");
                            let mut z = (etat.zoom * 100.0).round() as i32;
                            if ui.add(egui::Slider::new(&mut z, 25..=400).step_by(5.0).show_value(false)).changed() {
                                action = Some(ActionRuban::Zoom(z.max(25) as u32));
                            }
                            ui.label(format!("{} %", z));
                        });
                        ui.horizontal(|ui| {
                            if ui.small_button("Ajuster à la fenêtre").clicked() { action = Some(ActionRuban::Ajuster); }
                            if ui.small_button("50 %").clicked() { action = Some(ActionRuban::Zoom(50)); }
                            if ui.small_button("100 %").clicked() { action = Some(ActionRuban::Zoom(100)); }
                            if ui.small_button("150 %").clicked() { action = Some(ActionRuban::Zoom(150)); }
                        });
                        ui.horizontal(|ui| {
                            let mut g = etat.grille_visible;
                            if ui.checkbox(&mut g, "Grille").changed() { action = Some(ActionRuban::Grille(g)); }
                            if ui.small_button("⚙").on_hover_text("Configuration de la grille (espacement, couleur)").clicked() {
                                etat.grille_config_ouvert = true;
                            }
                            let mut t = etat.voir_types;
                            if ui.checkbox(&mut t, "Types").changed() { action = Some(ActionRuban::VoirTypes(t)); }
                            let mut a = etat.aimantation;
                            if ui.checkbox(&mut a, "Magnétisme").on_hover_text("Accrocher créations et déplacements sur la grille").changed() {
                                action = Some(ActionRuban::Aimantation(a));
                            }
                        });
                        ui.horizontal(|ui| {
                            let mut r = etat.voir_rubriques;
                            if ui.checkbox(&mut r, "Rubriques").on_hover_text("Afficher les rubriques dans les entités (ID_AFFICHER_RUBRIQUE)").changed() {
                                action = Some(ActionRuban::VoirRubriques(r));
                            }
                            let mut i = etat.voir_illustrations;
                            if ui.checkbox(&mut i, "Illustrations").on_hover_text("Afficher les illustrations (ID_AFFICHER_TITRE)").changed() {
                                action = Some(ActionRuban::VoirIllustrations(i));
                            }
                        });
                    });
                });
                sep(ui);
                // Pointeur (Sélection + Prof, côte à côte)
                panneau(ui, "Pointeur", pal.titre_panneau, &mut titres, |ui| {
                    if bouton_outil(ui, etat, icone_selection, "Sélection", Outil::Selection) {
                        action = Some(ActionRuban::Outil(Outil::Selection));
                    }
                    if bouton_outil(ui, etat, icone_prof, "Prof", Outil::Prof) {
                        action = Some(ActionRuban::Outil(Outil::Prof));
                    }
                });
                sep(ui);
                // MCD — ordre de l'original : Entité, Association, Héritage, Contrainte,
                // CIF, Règle, Lien, Cassure, Sous-modèle (grisés = pas encore implémentés) ;
                // deux rangées pour tenir dans la largeur
                panneau(ui, "MCD", pal.titre_panneau, &mut titres, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if bouton_outil(ui, etat, icone_entite, "Entité", Outil::Entite) {
                                action = Some(ActionRuban::Outil(Outil::Entite));
                            }
                            if bouton_outil(ui, etat, icone_association, "Association", Outil::Association) {
                                action = Some(ActionRuban::Outil(Outil::Association));
                            }
                            if bouton_outil(ui, etat, icone_heritage, "Héritage", Outil::Heritage) {
                                action = Some(ActionRuban::Outil(Outil::Heritage));
                            }
                            if bouton_outil(ui, etat, icone_contrainte, "Contrainte", Outil::Contrainte) {
                                action = Some(ActionRuban::Outil(Outil::Contrainte));
                            }
                            bouton_outil_grise(ui, etat, icone_cif, "CIF",
                                "CIF : présente dans l'original, pas encore implémentée dans le port");
                        });
                        ui.horizontal(|ui| {
                            if bouton_outil(ui, etat, icone_regle, "Règle", Outil::Regle) {
                                action = Some(ActionRuban::Outil(Outil::Regle));
                            }
                            if bouton_outil(ui, etat, icone_lien, "Lien", Outil::Lien) {
                                action = Some(ActionRuban::Outil(Outil::Lien));
                            }
                            if bouton_outil(ui, etat, icone_cassure, "Cassure", Outil::Cassure) {
                                action = Some(ActionRuban::Outil(Outil::Cassure));
                            }
                            bouton_outil_grise(ui, etat, icone_sous_modele, "Sous-modèle",
                                "Sous-modèle : présent dans l'original, pas encore implémenté dans le port");
                        });
                    });
                });
                sep(ui);
                // Illustration (+ Image grisé, comme l'original) ; deux rangées
                panneau(ui, "Illustration", pal.titre_panneau, &mut titres, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if bouton_outil(ui, etat, icone_texte, "Texte", Outil::Texte) {
                                action = Some(ActionRuban::Outil(Outil::Texte));
                            }
                            if bouton_outil(ui, etat, icone_ligne, "Ligne", Outil::Ligne) {
                                action = Some(ActionRuban::Outil(Outil::Ligne));
                            }
                            if bouton_outil(ui, etat, icone_fleche, "Flèche", Outil::Fleche) {
                                action = Some(ActionRuban::Outil(Outil::Fleche));
                            }
                            if bouton_outil(ui, etat, icone_rectangle, "Rectangle", Outil::Rectangle) {
                                action = Some(ActionRuban::Outil(Outil::Rectangle));
                            }
                        });
                        ui.horizontal(|ui| {
                            if bouton_outil(ui, etat, icone_ellipse, "Ellipse", Outil::Ellipse) {
                                action = Some(ActionRuban::Outil(Outil::Ellipse));
                            }
                            if bouton_outil(ui, etat, icone_crayon, "Crayon", Outil::Crayon) {
                                action = Some(ActionRuban::Outil(Outil::Crayon));
                            }
                            if bouton_outil(ui, etat, icone_image, "Image", Outil::Image) {
                                action = Some(ActionRuban::Outil(Outil::Image));
                            }
                        });
                    });
                });
                sep(ui);
                // Edition (commandes en 3 rangées)
                panneau(ui, "Edition", pal.titre_panneau, &mut titres, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            if ui.small_button("Annuler").on_hover_text("Annuler (Ctrl+Z)").clicked() {
                                action = Some(ActionRuban::Annuler);
                            }
                            if ui.small_button("Rétablir").on_hover_text("Rétablir (Ctrl+Y)").clicked() {
                                action = Some(ActionRuban::Refaire);
                            }
                            if ui.small_button("Tout sel.").on_hover_text("Tout sélectionner (Ctrl+A)").clicked() {
                                action = Some(ActionRuban::ToutSelectionner);
                            }
                            if ui.small_button("Inverser").on_hover_text("Inverser la sélection").clicked() {
                                action = Some(ActionRuban::InverserSelection);
                            }
                            if ui.small_button("Copier").on_hover_text("Copier la sélection (Ctrl+C)").clicked() {
                                action = Some(ActionRuban::Copier);
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.small_button("Couper").on_hover_text("Couper la sélection (Ctrl+X)").clicked() {
                                action = Some(ActionRuban::Couper);
                            }
                            if ui.small_button("Coller").on_hover_text("Coller (Ctrl+V)").clicked() {
                                action = Some(ActionRuban::Coller);
                            }
                            for (label, mode, aide) in [
                                ("G", Alignement::Gauche, "Aligner à gauche"),
                                ("CX", Alignement::CentreX, "Centrer horizontalement"),
                                ("D", Alignement::Droite, "Aligner à droite"),
                                ("H", Alignement::Haut, "Aligner en haut"),
                                ("CY", Alignement::CentreY, "Centrer verticalement"),
                                ("B", Alignement::Bas, "Aligner en bas"),
                            ] {
                                if ui.small_button(label).on_hover_text(aide).clicked() {
                                    action = Some(ActionRuban::Aligner(mode));
                                }
                            }
                        });
                        // ordre z (plans) : commandes ID_PREMIER/DERNIER/DEVANT/DERRIERE
                        ui.horizontal(|ui| {
                            if ui.small_button("Devant").on_hover_text("Avancer d'un plan (ID_DEVANT)").clicked() {
                                action = Some(ActionRuban::OrdreZ(OrdreZ::Devant));
                            }
                            if ui.small_button("Derrière").on_hover_text("Reculer d'un plan (ID_DERRIERE)").clicked() {
                                action = Some(ActionRuban::OrdreZ(OrdreZ::Derriere));
                            }
                            if ui.small_button("Premier").on_hover_text("Passer au premier plan (ID_PREMIER)").clicked() {
                                action = Some(ActionRuban::OrdreZ(OrdreZ::Premier));
                            }
                            if ui.small_button("Dernier").on_hover_text("Passer au dernier plan (ID_DERNIER)").clicked() {
                                action = Some(ActionRuban::OrdreZ(OrdreZ::Dernier));
                            }
                        });
                    });
                });
                sep(ui);
                // Fenêtres (Vue / Organiser grisés, comme le groupe de l'original)
                panneau(ui, "Fenêtres", pal.titre_panneau, &mut titres, |ui| {
                    bouton_outil_grise(ui, etat, icone_vue, "Vue",
                        "Vues multiples : présentes dans l'original, pas encore implémentées dans le port");
                    bouton_outil_grise(ui, etat, icone_organiser, "Organiser",
                        "Organiser : présent dans l'original, pas encore implémenté dans le port");
                });
                sep(ui);
                // Propriétés : visibilité des panneaux (cases de l'original :
                // Propriétés / MLD textuel / Script LDD)
                panneau(ui, "Propriétés", pal.titre_panneau, &mut titres, |ui| {
                    ui.vertical(|ui| {
                        ui.checkbox(&mut etat.voir_section_proprietes, "Propriétés")
                            .on_hover_text("Afficher les propriétés de la sélection dans le volet de droite");
                        ui.checkbox(&mut etat.voir_section_mld, "MLD")
                            .on_hover_text("Afficher le panneau MLD textuel docké en bas");
                        ui.checkbox(&mut etat.voir_section_ldd, "Script LDD")
                            .on_hover_text("Afficher la section Script LDD (SQL) du volet de droite");
                    });
                });
        });
        bande_titres(ui, &titres);
    });
    action
}
