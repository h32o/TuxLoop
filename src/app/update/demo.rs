//! Création du document de démonstration de débogage.
//! Extrait de app/update.rs le 2026-12-27 (refactoring SOLID).

use super::super::application::TuxloopApp;

impl TuxloopApp {
    pub(crate) fn demo(&mut self) {
        // --- Mode démo (débogage) : TUXLOOP_DEMO=1 → crée un MCD d'exemple ---
        if std::env::var("TUXLOOP_DEMO").is_ok() && self.frames_capture == 1 {
            let eid = self.etat.doc.ajouter_entite(150.0, 120.0);
            if let Some(e) = self.etat.doc.entite_mut(eid) {
                e.nom = "ETUDIANT".into();
                // cases cochées + commentaire pour vérifier visuellement le
                // volet Propriétés (mode débogage uniquement)
                if let Some(r) = e.rubriques.first_mut() {
                    r.not_null = true;
                    r.unique = true;
                    r.commentaire = "exemple".into();
                }
            }
            // sélectionne l'entité pour afficher son volet Propriétés
            self.etat
                .selection
                .ajouter(crate::domain::model::Cible::Entite(eid));
            let aid = self.etat.doc.ajouter_association(450.0, 120.0);
            if let Some(a) = self.etat.doc.association_mut(aid) {
                a.nom = "PASSE".into();
            }
            self.etat.doc.ajouter_lien(eid, aid);
            let eid2 = self.etat.doc.ajouter_entite(150.0, 300.0);
            if let Some(e) = self.etat.doc.entite_mut(eid2) {
                e.nom = "ENTREPRISE".into();
            }
            let aid2 = self.etat.doc.ajouter_association(450.0, 300.0);
            if let Some(a) = self.etat.doc.association_mut(aid2) {
                a.nom = "EMPLOIE".into();
            }
            self.etat.doc.ajouter_lien(eid2, aid2);
            // héritage : ENTREPRISE parent, l'autre entité enfant
            let hid = self.etat.doc.heritage_parent(eid2);
            self.etat.doc.heritage_ajouter_enfant(hid, eid);
        }
    }
}

