//! Rectangle sérialisé d'une contrainte d'intégrité.
//! Responsabilité : conserver la géométrie brute et l'instantané sémantique
//! qui conditionne son rejeu, sans inventer de règle de recalcul.

use serde::{Deserialize, Serialize};

/// Valeurs qui doivent rester inchangées pour rejouer le RECT original.
/// La position est exclue de la comparaison : un déplacement translate le RECT.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrainteRectSemanticsLoo {
    pub contrainte_id: u32,
    pub x: i32,
    pub y: i32,
    pub rayon: i32,
    pub type_contrainte: i32,
    pub nom: String,
    pub commentaire: String,
    pub script_sql: String,
}

/// RECT original `[left, top, right, bottom]` et sa fraîche sémantique.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrainteRectLoo {
    pub version: i32,
    pub semantics: ContrainteRectSemanticsLoo,
    pub rect: [i32; 4],
}
