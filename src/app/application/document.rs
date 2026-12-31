//! Commandes document et historique : annuler, refaire, fermer, ajuster la vue.
//! Extrait de app/application.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use super::TuxloopApp;

impl TuxloopApp {
    /// Installe un nouveau point de référence après une ouverture réussie.
    /// L'historique de l'ancien document ne doit jamais être appliqué au nouveau.
    pub(crate) fn reinitialiser_apres_ouverture(&mut self) {
        self.etat.doc_enregistre = self.etat.doc.clone();
        self.doc_sauvegarde = self.etat.doc.clone();
        self.historique.vider();
        self.changement_en_cours = false;
        self.etat.sale = false;
    }

    /// Met à jour la référence « enregistrée » après une écriture réussie,
    /// sans effacer l'historique ni le point de comparaison de la frame.
    pub(crate) fn marquer_comme_enregistre(&mut self) {
        self.etat.doc_enregistre = self.etat.doc.clone();
        self.etat.sale = false;
    }

    /// Annuler (Ctrl+Z) : restaure l'état précédent du document.
    pub(crate) fn annuler(&mut self) {
        if let Some(avant) = self.historique.annuler(&self.etat.doc) {
            self.etat.doc = avant;
            self.doc_sauvegarde = self.etat.doc.clone();
            self.changement_en_cours = false;
            self.etat.sale = self.etat.doc != self.etat.doc_enregistre;
        }
    }

    /// Refaire (Ctrl+Y ou Ctrl+Maj+Z).
    pub(crate) fn refaire(&mut self) {
        if let Some(apres) = self.historique.refaire(&self.etat.doc) {
            self.etat.doc = apres;
            self.doc_sauvegarde = self.etat.doc.clone();
            self.changement_en_cours = false;
            self.etat.sale = self.etat.doc != self.etat.doc_enregistre;
        }
    }

    /// « Fermer » (ID_FILE_CLOSE de l'original) : revient à un document vide,
    /// en oubliant le chemin et l'historique d'annulation.
    pub(crate) fn fermer_document(&mut self) {
        // Ferme l'onglet courant (MDI). S'il ne reste qu'un onglet,
        // close_tab réinitialise le document au lieu de le fermer.
        let idx = self.active_tab;
        self.close_tab(idx);
    }

    /// « Ajuster la vue » : zoome et centre la feuille pour que tout le contenu soit visible.
    pub(crate) fn ajuster_vue(&mut self) {
        let Some(r) = self.dernier_canvas else { return };
        match self
            .etat
            .doc
            .bornes(self.etat.voir_types, self.etat.voir_rubriques, self.etat.formalisme)
        {
            Some(b) => {
                let marge = 50.0;
                let zx = (r.width() - 2.0 * marge) / b.l.max(1.0);
                let zy = (r.height() - 2.0 * marge) / b.h.max(1.0);
                let z = zx.min(zy).clamp(0.05, 8.0);
                let c = b.centre();
                self.etat.zoom = z;
                self.etat.origine = Some(egui::Pos2::new(
                    r.center().x - c[0] * z,
                    r.center().y - c[1] * z,
                ));
            }
            None => {
                self.etat.zoom = 1.0;
                self.etat.origine = Some(r.min + egui::vec2(40.0, 40.0));
            }
        }
    }
}
