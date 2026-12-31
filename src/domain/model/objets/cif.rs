//! Lien CIF : connexion entre un cercle CDrawCif et une cible.

use serde::{Deserialize, Serialize};

/// Un lien CIF : connexion entre un cercle CDrawCif et une cible
/// (entité ou association) via une chaîne de 2 arcs CDrawArcCif.
/// Le marqueur genre 4 (champ 39=4) du texte block[1] de l'arc de tête
/// porte : champ 51=type (copie du cercle), champ 52=rôle (1=entité, 0=association),
/// champ 55=lissage cassure.
/// REA 2026-12-27 : scratchpad/rea-cif-findings.md §2/§5.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CifLien {
    /// ID modèle de la cible (entité ou association)
    pub cible_id: u32,
    /// true = cible entité, false = cible association (champ 52 du marqueur genre 4)
    pub est_entite: bool,
    /// Points de cassure (plis) sur le lien
    #[serde(default)]
    pub points: Vec<[f32; 2]>,
    /// Lissage cassure (champ 55 du marqueur genre 4, direct)
    #[serde(default)]
    pub lissage: bool,
}
