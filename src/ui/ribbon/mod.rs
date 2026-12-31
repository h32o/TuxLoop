//! ui/ribbon/ — Le ruban style Looping (Office 2007) : bouton Fichier,
//! panneaux d'outils côte à côte, titres centrés. Icônes dessinées.

use crate::domain::model::{Alignement, OrdreZ, Outil};
use eframe::egui::Color32;

/// Couleurs du ruban (gris clair, accents bleus Office)
pub(crate) const BOUTON_SURVOL: Color32 = Color32::from_rgb(0xcd, 0xe5, 0xf8);
pub(crate) const BOUTON_ACTIF: Color32 = Color32::from_rgb(0xb4, 0xd6, 0xf2);
pub(crate) const ACCENT: Color32 = Color32::from_rgb(0x2a, 0x56, 0x99);

/// Actions que le ruban peut demander à l'application
pub enum ActionRuban {
    Outil(Outil),
    Nouveau,
    Ouvrir,
    Enregistrer,
    EnregistrerSous,
    Fermer,
    APropos,
    ExporterLdd,
    ExporterMldXml,
    ExporterImage,
    CopierImage,
    Imprimer,
    ImprimerRapide,
    Apercu,
    Retroconception,
    Annuler,
    Refaire,
    Zoom(u32),
    Ajuster,
    Formalisme(crate::domain::model::Formalisme),
    ModeMcd(i32),
    ModeUml(i32),
    Grille(bool),
    VoirTypes(bool),
    VoirRubriques(bool),
    VoirIllustrations(bool),
    Aimantation(bool),
    Theme(bool),
    ToutSelectionner,
    InverserSelection,
    Copier,
    Couper,
    Coller,
    Aligner(Alignement),
    OrdreZ(OrdreZ),
    Quitter,
}

mod widgets;
mod icons;
mod layout;

pub use layout::dessine;
