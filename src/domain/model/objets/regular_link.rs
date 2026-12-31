//! Métadonnées de format d'un lien régulier.
//! Responsabilité : conserver l'orientation et l'étiquette indépendamment du
//! brut optionnel, puis déterminer si une chaîne v51 peut encore être rejouée.

use serde::{Deserialize, Serialize};
use crate::domain::model::types::Cardinalite;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RegularLinkHeadOwnerLoo {
    #[default]
    Entite,
    Association,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RegularLinkLabelLoo {
    /// Numérotation automatique au moment de l'écriture.
    #[default]
    Auto,
    /// Texte exact du slot 0, y compris une chaîne vide.
    Texte(String),
    /// Slot 0 absent dans le fichier source.
    Absent,
}

/// Orientation et politique d'étiquette conservées même après une édition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RegularLinkLayout {
    pub head_owner: RegularLinkHeadOwnerLoo,
    pub etiquette: RegularLinkLabelLoo,
}

/// Propriétaire résolu vers le modèle, sans figer les ids du fichier source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegularLinkOwnerLoo {
    Entite(u32),
    Association(u32),
    Segment(i32),
    Aucun,
    Inconnu(i32),
}

/// Un arc ou un texte de la chaîne, dans l'ordre de la collection MFC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegularRecordLoo {
    pub id: i32,
    pub classe: String,
    /// Corps de phase 1 complet ; l'id à l'offset 100 est patché à l'écriture.
    pub corps: Vec<u8>,
    pub block: [i32; 6],
    pub proprietaire: RegularLinkOwnerLoo,
    pub arc_point: Option<[i32; 2]>,
    /// CRattach original complet, prioritaire sur arc_point à la réémission.
    #[serde(default)]
    pub arc_extra: Option<[u8; 14]>,
}

/// Champs sémantiques et de format qui doivent rester identiques pour rejouer
/// le brut. Les points sont canoniques : entité → association.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegularLinkSemantics {
    pub entite_id: u32,
    pub association_id: u32,
    pub card_entite: Cardinalite,
    pub card_asso: Cardinalite,
    pub points: Vec<[f32; 2]>,
    pub role_libelle: String,
    pub role_afficher: bool,
    pub identifiant_relatif: bool,
    pub card_min: Option<u32>,
    pub card_max: Option<u32>,
    pub suffixer_cles: bool,
    pub renommer_cle: bool,
    pub lissage: bool,
    #[serde(default)]
    pub layout: RegularLinkLayout,
}

/// Chaîne régulière complète et son instantané sémantique de référence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegularLinkLoo {
    pub version: i32,
    pub semantics: RegularLinkSemantics,
    pub records: Vec<RegularRecordLoo>,
}
