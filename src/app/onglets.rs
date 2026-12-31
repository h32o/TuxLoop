//! Onglet document MDI : état sauvegardé lorsque l'onglet est inactif.
//! Extrait de app.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::history::Historique;
use crate::domain::model::Document;
use super::etat::Etat;

/// Un onglet document (MDI) : état complet d'un document ouvert.
/// L'onglet actif voit son état « vivant » dans TuxloopApp.etat/historique/
/// doc_sauvegarde ; les onglets inactifs stockent leur état ici.
pub struct TabSlot {
    pub etat: Etat,
    pub historique: Historique,
    pub doc_sauvegarde: Document,
}

impl TabSlot {
    pub(crate) fn neuf() -> Self {
        Self {
            etat: Etat::default(),
            historique: Historique::nouveau(),
            doc_sauvegarde: Document::neuf(),
        }
    }
}
