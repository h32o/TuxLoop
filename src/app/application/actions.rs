//! Presse-papiers texte et distribution des actions du ruban.
//! Extrait de app/application.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::PressePapiers;
use crate::ui::ribbon::ActionRuban;
use eframe::egui;
use super::TuxloopApp;
use super::super::impression::CapturePurpose;

impl TuxloopApp {
    /// Copie la sélection dans le presse-papiers (JSON interne + presse-papiers OS).
    pub(crate) fn copier_selection(&mut self, ctx: &egui::Context) {
        if self.etat.selection.vide() {
            return;
        }
        let extrait = self.etat.doc.extraire(&self.etat.selection);
        if let Ok(texte) = serde_json::to_string(&PressePapiers::nouveau(extrait)) {
            ctx.copy_text(texte.clone());
            self.etat.presse_papiers = Some(texte);
        }
    }

    /// Colle un extrait Looping (JSON), décalé de (20, 20) à chaque collage.
    pub(crate) fn coller_texte(&mut self, texte: &str) {
        let Some(pp) = PressePapiers::depuis_texte(texte) else {
            return;
        };
        let sel = match self.etat.doc.coller(&pp.document, 20.0, 20.0) {
            Ok(sel) => sel,
            Err(e) => {
                eprintln!("collage impossible : {e}");
                return;
            }
        };
        if !sel.vide() {
            self.etat.selection = sel;
            self.etat.presse_papiers = Some(texte.to_string());
        }
    }

    pub(crate) fn traiter_action(&mut self, ctx: &egui::Context, action: ActionRuban) {
        match action {
            ActionRuban::Outil(o) => self.etat.choisir_outil(o),
            ActionRuban::Annuler => self.annuler(),
            ActionRuban::Refaire => self.refaire(),
            ActionRuban::Nouveau => {
                // Nouvel onglet document (MDI) au lieu de réinitialiser le courant
                self.new_tab();
            }
            ActionRuban::Ouvrir => {
                if let Some(chemin) = rfd::FileDialog::new()
                    .add_filter(
                        "Tuxloop (.loo) / JSON",
                        &["loo", "Loo", "LOO", "json", "JSON"],
                    )
                    .pick_file()
                {
                    // Si le fichier est déjà ouvert dans un onglet, basculer dessus
                    let deja_ouvert = self
                        .tabs
                        .iter()
                        .enumerate()
                        .find(|(i, t)| {
                            *i != self.active_tab
                                && t.etat.chemin.as_deref() == Some(chemin.as_path())
                        })
                        .map(|(i, _)| i);
                    if let Some(idx) = deja_ouvert {
                        self.switch_tab(idx);
                        return;
                    }
                    // Si l'onglet courant est vierge (pas de fichier, pas de modif,
                    // document vide), on réutilise cet onglet au lieu d'en créer un.
                    let courant_vierge = self.etat.chemin.is_none()
                        && !self.etat.sale
                        && self.etat.doc.entites.is_empty()
                        && self.etat.doc.associations.is_empty()
                        && self.etat.doc.illustrations.is_empty();
                    if !courant_vierge {
                        self.new_tab();
                    }
                    match crate::infra::storage::ouvrir_nimporte(&chemin) {
                        Ok((doc, avertissements)) => {
                            // Détecter un document vide avec avertissements :
                            // signe probable d'un parse partiel échoué.
                            let vide = doc.entites.is_empty()
                                && doc.associations.is_empty()
                                && doc.liens.is_empty()
                                && doc.illustrations.is_empty();
                            if vide && !avertissements.is_empty() {
                                self.erreur_ouverture = Some(format!(
                                    "Fichier lu mais aucun objet décodé.\n\nAvertissements :\n{}",
                                    avertissements.join("\n")
                                ));
                                return;
                            }
                            self.etat.doc = doc;
                            // La vue active n'est pas persistée dans le .loo : l'original
                            // rouvre en MCD. Préserver la surcharge explicite des captures.
                            if std::env::var("TUXLOOP_FORMALISME").is_err() {
                                self.etat.formalisme = crate::domain::model::Formalisme::Mcd;
                            }
                            self.etat.chemin = Some(chemin);
                            self.etat.selection.effacer();
                            self.reinitialiser_apres_ouverture();
                            self.ajuster_vue();
                            for a in avertissements {
                                eprintln!("avertissement : {a}");
                            }
                        }
                        Err(e) => {
                            eprintln!("erreur d'ouverture : {e}");
                            self.erreur_ouverture = Some(format!("{e}"));
                        }
                    }
                }
            }
            ActionRuban::Enregistrer => {
                // enregistrer dans le format du fichier courant (.loo ou .json) ;
                // sans chemin courant, demander un nom (filtres .loo et .json)
                let chemin = self.etat.chemin.clone().or_else(|| {
                    rfd::FileDialog::new()
                        .add_filter(
                            "Tuxloop (.loo) / JSON",
                            &["loo", "Loo", "LOO", "json", "JSON"],
                        )
                        .save_file()
                });
                if let Some(c) = chemin {
                    match crate::infra::storage::enregistrer(&self.etat.doc, &c) {
                        Ok(avertissements) => {
                            for a in avertissements {
                                eprintln!("avertissement : {a}");
                            }
                            self.etat.chemin = Some(c);
                            self.marquer_comme_enregistre();
                        }
                        Err(e) => eprintln!("erreur d'enregistrement : {e}"),
                    }
                }
            }
            ActionRuban::EnregistrerSous => {
                if let Some(c) = rfd::FileDialog::new()
                    .add_filter(
                        "Tuxloop (.loo) / JSON",
                        &["loo", "Loo", "LOO", "json", "JSON"],
                    )
                    .save_file()
                {
                    match crate::infra::storage::enregistrer(&self.etat.doc, &c) {
                        Ok(avertissements) => {
                            for a in avertissements {
                                eprintln!("avertissement : {a}");
                            }
                            self.etat.chemin = Some(c);
                            self.marquer_comme_enregistre();
                        }
                        Err(e) => eprintln!("erreur d'enregistrement : {e}"),
                    }
                }
            }
            ActionRuban::ExporterLdd => {
                match crate::domain::iogen::try_script_ldd(&self.etat.doc) {
                    Err(avertissements) => {
                        self.erreur_export = Some(format!(
                            "État SGBD incomplet ou obsolète. Aucun fichier n'a été créé.\n\n{}",
                            avertissements.join("\n")
                        ));
                    }
                    Ok(script) => {
                        if let Some(c) = rfd::FileDialog::new()
                            .add_filter("SQL (LDD)", &["sql"])
                            .save_file()
                        {
                            if let Err(e) = std::fs::write(&c, script) {
                                self.erreur_export = Some(format!(
                                    "Écriture de {} impossible : {e}",
                                    c.display()
                                ));
                            }
                        }
                    }
                }
            }
            ActionRuban::ExporterMldXml => {
                if let Some(c) = rfd::FileDialog::new()
                    .add_filter("XML", &["xml"])
                    .set_file_name("mld.xml")
                    .save_file()
                {
                    let xml = crate::domain::iogen::mld_xml(&self.etat.doc);
                    let _ = std::fs::write(&c, xml);
                }
            }
            ActionRuban::Retroconception => {
                self.etat.retro_ouvert = true;
                self.etat.retro_sql.clear();
            }
            ActionRuban::Zoom(p) => {
                // ancre le zoom au centre de la vue, comme Ctrl+= / Ctrl+-
                let cible = (p as f32 / 100.0).clamp(0.05, 8.0);
                self.zoom_centre(cible / self.etat.zoom.max(0.05));
            }
            ActionRuban::Ajuster => self.ajuster_vue(),
            ActionRuban::Formalisme(f) => self.etat.formalisme = f,
            ActionRuban::ModeMcd(m) => {
                self.etat.doc.mode_mcd = m;
                self.etat.formalisme = crate::domain::model::Formalisme::Mcd;
                self.etat.sale = true;
            }
            ActionRuban::ModeUml(m) => {
                self.etat.doc.mode_uml = m;
                self.etat.formalisme = crate::domain::model::Formalisme::Uml;
                self.etat.sale = true;
            }
            ActionRuban::Theme(s) => self.etat.sombre = s,
            ActionRuban::Grille(v) => self.etat.grille_visible = v,
            ActionRuban::VoirTypes(v) => self.etat.voir_types = v,
            ActionRuban::VoirRubriques(v) => self.etat.voir_rubriques = v,
            ActionRuban::VoirIllustrations(v) => self.etat.voir_illustrations = v,
            ActionRuban::Aimantation(v) => self.etat.aimantation = v,
            ActionRuban::OrdreZ(mode) => {
                let sel = self.etat.selection.clone();
                self.etat.doc.ordre_z(&sel, mode);
            }
            ActionRuban::Fermer => {
                if self.etat.sale {
                    self.confirm_fermer = true;
                } else {
                    self.fermer_document();
                }
            }
            ActionRuban::APropos => self.a_propos_ouvert = true,
            ActionRuban::ExporterImage => {
                if let Some(c) = rfd::FileDialog::new()
                    .add_filter("Image PNG", &["png"])
                    .add_filter("Image JPEG", &["jpg", "jpeg"])
                    .set_file_name("modele.png")
                    .save_file()
                {
                    // Capture haute résolution par tuiles ; l'assemblage
                    // déclenchera l'export (voir handler Screenshot)
                    self.preparer_capture_tuiles(ctx, CapturePurpose::ExportImage(c));
                }
            }
            ActionRuban::CopierImage => {
                self.preparer_capture_tuiles(ctx, CapturePurpose::Clipboard);
            }
            ActionRuban::Apercu => {
                // Capture le rendu réel du canvas avant d'ouvrir l'aperçu
                self.preparer_capture_tuiles(ctx, CapturePurpose::Preview);
            }
            ActionRuban::Imprimer => {
                self.preparer_capture_tuiles(ctx, CapturePurpose::PrintPdf);
            }
            ActionRuban::ImprimerRapide => {
                // Impression directe sans aperçu (même chemin PDF que Imprimer ;
                // la distinction dialogue/impression directe de l'original ne
                // s'applique pas à notre génération PDF).
                self.preparer_capture_tuiles(ctx, CapturePurpose::PrintPdf);
            }
            ActionRuban::ToutSelectionner => self.etat.selection.tout_selectionner(&self.etat.doc),
            ActionRuban::InverserSelection => self.etat.selection.inverser(&self.etat.doc),
            ActionRuban::Copier => self.copier_selection(ctx),
            ActionRuban::Couper => {
                // couper = copier puis supprimer la sélection (annulable via l'historique)
                self.copier_selection(ctx);
                if !self.etat.selection.vide() {
                    let sel = self.etat.selection.clone();
                    self.etat.doc.supprimer(&sel);
                    self.etat.selection.effacer();
                }
            }
            ActionRuban::Coller => {
                if let Some(texte) = self.etat.presse_papiers.clone() {
                    self.coller_texte(&texte);
                }
            }
            ActionRuban::Aligner(mode) => {
                let sel = self.etat.selection.clone();
                self.etat
                    .doc
                    .aligner(&sel, mode, self.etat.voir_types, self.etat.voir_rubriques, self.etat.formalisme);
            }
            ActionRuban::Quitter => {
                if self.etat.sale {
                    self.confirm_quitter = true;
                } else {
                    std::process::exit(0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::TuxloopApp;
    use crate::domain::model::{Formalisme, SgbD};
    use crate::ui::ribbon::ActionRuban;
    use eframe::egui;

    #[test]
    fn commandes_de_mode_activent_le_formalisme_correspondant() {
        let mut app = TuxloopApp::default();
        let ctx = egui::Context::default();

        app.etat.formalisme = Formalisme::Mld;
        app.traiter_action(&ctx, ActionRuban::ModeUml(1));
        assert_eq!(app.etat.formalisme, Formalisme::Uml);
        assert_eq!(app.etat.doc.mode_uml, 1);
        assert!(app.etat.sale);

        app.traiter_action(&ctx, ActionRuban::ModeMcd(2));
        assert_eq!(app.etat.formalisme, Formalisme::Mcd);
        assert_eq!(app.etat.doc.mode_mcd, 2);
    }

    #[test]
    fn export_ldd_custom_incomplet_est_bloque_avant_le_dialogue() {
        let mut app = TuxloopApp::default();
        let ctx = egui::Context::default();
        app.etat.doc.sgbd = SgbD::Custom;

        app.traiter_action(&ctx, ActionRuban::ExporterLdd);

        let message = app.erreur_export.expect("diagnostic export custom");
        assert!(message.contains("Aucun fichier n'a été créé"));
        assert!(message.contains("paramètres absents ou obsolètes"));
    }
}
