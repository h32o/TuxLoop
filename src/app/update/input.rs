//! Raccourcis clavier, ajustement initial et barrière d'historique.
//! Extrait de app/update.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::Outil;
use crate::ui::ribbon::ActionRuban;
use eframe::egui;
use super::super::application::TuxloopApp;

impl TuxloopApp {
    pub(crate) fn handle_input(&mut self, ctx: &egui::Context) {
        // --- Raccourcis clavier standard ---
        let mods = ctx.input(|i| i.modifiers);
        let presse = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        // ne pas intercepter les raccourcis quand un champ de texte a le focus
        let champ_actif = ctx.memory(|m| m.focused().is_some());
        // Fermeture fenêtre (croix) : veto si des modifications ne sont pas enregistrées ;
        // la boîte de confirmation s'affichera dans cette même frame (eframe 0.27 n'a pas
        // de on_close_event : il faut annuler via ViewportCommand::CancelClose).
        if ctx.input(|i| i.viewport().close_requested()) && self.etat.sale && !self.confirm_quitter
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_quitter = true;
        }
        if mods.ctrl && presse(egui::Key::Z) && !mods.shift {
            self.annuler(); // Ctrl+Z : annuler
        } else if mods.ctrl && (presse(egui::Key::Y) || (mods.shift && presse(egui::Key::Z))) {
            self.refaire(); // Ctrl+Y / Ctrl+Maj+Z : refaire
        }
        if mods.ctrl && presse(egui::Key::N) {
            self.traiter_action(ctx, ActionRuban::Nouveau); // Ctrl+N
        }
        if mods.ctrl && presse(egui::Key::O) {
            self.traiter_action(ctx, ActionRuban::Ouvrir); // Ctrl+O
        }
        if mods.ctrl && presse(egui::Key::S) {
            // Ctrl+S / Ctrl+Maj+S
            self.traiter_action(
                ctx,
                if mods.shift {
                    ActionRuban::EnregistrerSous
                } else {
                    ActionRuban::Enregistrer
                },
            );
        }
        if mods.ctrl && presse(egui::Key::W) {
            self.traiter_action(ctx, ActionRuban::Fermer); // Ctrl+W : fermer le document
        }
        if !champ_actif && mods.ctrl && presse(egui::Key::A) {
            self.etat.selection.tout_selectionner(&self.etat.doc); // Ctrl+A : tout sélectionner
        }
        if !champ_actif && mods.ctrl && presse(egui::Key::C) {
            self.copier_selection(ctx); // Ctrl+C : copier
        }
        if !champ_actif && mods.ctrl && presse(egui::Key::X) {
            self.traiter_action(ctx, ActionRuban::Couper); // Ctrl+X : couper
        }
        if mods.ctrl && presse(egui::Key::P) {
            self.traiter_action(ctx, ActionRuban::Apercu); // Ctrl+P : aperçu avant impression
        }
        // Ctrl+V : egui transmet le contenu du presse-papiers via Event::Paste
        if !champ_actif {
            let colles: Vec<String> = ctx.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Paste(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect()
            });
            for texte in colles {
                self.coller_texte(&texte);
            }
        }
        if mods.ctrl && presse(egui::Key::Num0) {
            self.ajuster_vue(); // Ctrl+0 : ajuster la vue
        }
        if mods.ctrl && presse(egui::Key::Equals) {
            self.zoom_centre(1.1); // Ctrl+=
        }
        if mods.ctrl && presse(egui::Key::Minus) {
            self.zoom_centre(1.0 / 1.1); // Ctrl+-
        }
        // Échap : annule l'héritage/lien/tracé multi-clics en cours et revient à la sélection
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.etat.choisir_outil(Outil::Selection);
        }
        // Suppr / Retour : supprime les objets sélectionnés (avec liens/héritages)
        if !champ_actif
            && !self.etat.selection.vide()
            && ctx
                .input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
        {
            let sel = self.etat.selection.clone();
            self.etat.doc.supprimer(&sel);
            self.etat.selection.effacer();
        }
    }
}

impl TuxloopApp {
    pub(crate) fn startup_fit(&mut self) {
        // Ajuste la vue au démarrage si un fichier a été passé en argument
        if self.ajuster_au_demarrage && self.dernier_canvas.is_some() {
            self.ajuster_au_demarrage = false;
            self.ajuster_vue();
        }
    }
}

impl TuxloopApp {
    pub(crate) fn history_barrier(&mut self) {
        // --- Historique : détecte les modifications du document frame par frame ---
        // Un « geste » continu (frappe dans un champ, glisser-déposer) ne crée
        // qu'un seul point d'annulation.
        let change = self.etat.doc != self.doc_sauvegarde;
        if change {
            if !self.changement_en_cours {
                self.historique.pousser(&self.doc_sauvegarde);
                self.changement_en_cours = true;
            }
            self.doc_sauvegarde = self.etat.doc.clone();
        } else {
            self.changement_en_cours = false;
        }
        // `doc_sauvegarde` est le dernier état observé, pas le dernier état écrit.
        // La comparaison avec la référence enregistrée couvre aussi les éditions
        // des panneaux qui ne positionnent pas elles-mêmes le drapeau `sale`.
        if change || self.etat.sale {
            self.etat.sale = self.etat.doc != self.etat.doc_enregistre;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TuxloopApp;
    use crate::domain::model::Document;

    fn application_ouverte(doc: Document) -> TuxloopApp {
        let mut app = TuxloopApp::default();
        app.etat.doc = doc;
        app.reinitialiser_apres_ouverture();
        app
    }

    #[test]
    fn ouverture_reinitialise_l_historique() {
        let mut doc = Document::neuf();
        doc.ajouter_entite(100.0, 100.0);
        let attendu = doc.clone();
        let mut app = application_ouverte(doc);

        app.history_barrier();
        assert!(!app.etat.sale);
        assert!(!app.historique.peut_annuler());
        app.annuler();
        assert_eq!(app.etat.doc, attendu);
        assert!(!app.etat.sale);
    }

    #[test]
    fn annulation_et_refait_suivent_la_reference_enregistree() {
        let mut app = application_ouverte(Document::neuf());
        let vierge = app.etat.doc.clone();
        app.etat.doc.ajouter_entite(100.0, 100.0);
        app.history_barrier();
        assert!(app.etat.sale);
        assert!(app.historique.peut_annuler());

        app.annuler();
        assert_eq!(app.etat.doc, vierge);
        assert!(!app.etat.sale);
        app.refaire();
        assert!(app.etat.sale);
    }

    #[test]
    fn enregistrement_dans_la_meme_frame_conserve_l_historique() {
        let mut app = application_ouverte(Document::neuf());
        app.etat.doc.ajouter_entite(100.0, 100.0);
        app.history_barrier();
        app.history_barrier();
        assert!(app.historique.peut_annuler());

        app.etat.doc.entites[0].nom = "Nom enregistré".into();
        app.marquer_comme_enregistre();
        app.history_barrier();
        assert!(!app.etat.sale);
        assert_eq!(app.doc_sauvegarde, app.etat.doc);

        app.annuler();
        assert_eq!(app.etat.doc.entites[0].nom, "Entité 1");
        assert!(app.etat.sale);
    }

    #[test]
    fn references_enregistrees_suivent_les_onglets() {
        let mut doc = Document::neuf();
        doc.ajouter_entite(100.0, 100.0);
        let initial = doc.clone();
        let mut app = application_ouverte(doc);

        app.new_tab();
        assert!(app.etat.doc.entites.is_empty());
        assert!(!app.etat.sale);
        app.switch_tab(0);
        assert_eq!(app.etat.doc, initial);
        assert_eq!(app.etat.doc_enregistre, initial);
        assert!(!app.etat.sale);
    }
}

