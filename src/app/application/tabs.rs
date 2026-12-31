//! Gestion des onglets documents MDI.
//! Extrait de app/application.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::history::Historique;
use crate::domain::model::Document;
use super::TuxloopApp;
use super::super::etat::Etat;
use super::super::onglets::TabSlot;

impl TuxloopApp {
    // --- Gestion des onglets (MDI) ---

    /// Titre affiché d'un onglet (nom de fichier ou « Sans titre »).
    pub(crate) fn tab_title(&self, index: usize) -> String {
        let etat = if index == self.active_tab {
            &self.etat
        } else {
            &self.tabs[index].etat
        };
        let base = match &etat.chemin {
            Some(p) => p
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Sans titre".to_string()),
            None => "Sans titre".to_string(),
        };
        if etat.sale {
            format!("{} *", base)
        } else {
            base
        }
    }

    /// Bascule vers un autre onglet en échangeant l'état vivant avec l'état
    /// sauvegardé du slot cible. Après l'échange, tabs[active_tab] redevient
    /// un slot factice et self.etat contient l'état de l'onglet cible.
    pub(crate) fn switch_tab(&mut self, index: usize) {
        if index == self.active_tab || index >= self.tabs.len() {
            return;
        }
        let old = self.active_tab;
        // Sauvegarde l'état vivant dans le slot de l'ancien onglet
        std::mem::swap(&mut self.etat, &mut self.tabs[old].etat);
        std::mem::swap(&mut self.historique, &mut self.tabs[old].historique);
        std::mem::swap(&mut self.doc_sauvegarde, &mut self.tabs[old].doc_sauvegarde);
        // Restaure l'état de l'onglet cible dans le vivant
        std::mem::swap(&mut self.etat, &mut self.tabs[index].etat);
        std::mem::swap(&mut self.historique, &mut self.tabs[index].historique);
        std::mem::swap(
            &mut self.doc_sauvegarde,
            &mut self.tabs[index].doc_sauvegarde,
        );
        self.active_tab = index;
        self.changement_en_cours = false;
    }

    /// Crée un nouvel onglet vide et bascule dessus.
    pub(crate) fn new_tab(&mut self) {
        // Sauvegarde l'état vivant dans le slot courant
        let old = self.active_tab;
        std::mem::swap(&mut self.etat, &mut self.tabs[old].etat);
        std::mem::swap(&mut self.historique, &mut self.tabs[old].historique);
        std::mem::swap(&mut self.doc_sauvegarde, &mut self.tabs[old].doc_sauvegarde);
        // Nouveau slot factice pour le nouvel onglet
        self.tabs.push(TabSlot::neuf());
        self.active_tab = self.tabs.len() - 1;
        // L'état vivant est déjà neuf (échangé depuis le slot factice neuf)
        std::mem::swap(&mut self.etat, &mut self.tabs[self.active_tab].etat);
        std::mem::swap(
            &mut self.historique,
            &mut self.tabs[self.active_tab].historique,
        );
        std::mem::swap(
            &mut self.doc_sauvegarde,
            &mut self.tabs[self.active_tab].doc_sauvegarde,
        );
        self.changement_en_cours = false;
        self.ajuster_au_demarrage = true;
    }

    /// Ferme l'onglet d'index donné. Retourne false s'il reste des
    /// modifications non enregistrées (l'appelant doit confirmer).
    pub(crate) fn close_tab(&mut self, index: usize) {
        if self.tabs.len() <= 1 {
            // Dernier onglet : on ne ferme pas, on réinitialise le document
            self.etat = Etat::default();
            self.historique = Historique::nouveau();
            self.doc_sauvegarde = Document::neuf();
            self.changement_en_cours = false;
            return;
        }
        if index == self.active_tab {
            // L'état vivant appartient à cet onglet : on le jeter
            self.tabs.remove(index);
            // Basculer sur l'onglet précédent (ou le suivant si on ferme le premier)
            let new_active = if index > 0 { index - 1 } else { 0 };
            self.active_tab = new_active;
            // Restaurer l'état de l'onglet désormais actif
            std::mem::swap(&mut self.etat, &mut self.tabs[new_active].etat);
            std::mem::swap(&mut self.historique, &mut self.tabs[new_active].historique);
            std::mem::swap(
                &mut self.doc_sauvegarde,
                &mut self.tabs[new_active].doc_sauvegarde,
            );
        } else {
            self.tabs.remove(index);
            if index < self.active_tab {
                self.active_tab -= 1;
            }
        }
        self.changement_en_cours = false;
    }
}
