//! Association : rectangle arrondi, rubriques propres et géométrie d'affichage.

use serde::{Deserialize, Serialize};
use super::rubrique::Rubrique;
use super::boite::Boite;
use super::textes::TextesObjetLoo;

/// Une association — rectangle arrondi
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Association {
    pub id: u32,
    pub nom: String,
    /// Commentaire du texte slot 2, une entrée de CStringList par ligne.
    #[serde(default)]
    pub commentaire: String,
    pub x: f32,
    pub y: f32,
    #[serde(default = "default_largeur_asso")]
    pub largeur: f32,
    #[serde(default = "default_hauteur_asso")]
    pub hauteur: f32,
    #[serde(default)]
    pub rubriques: Vec<Rubrique>,
    /// Marge d'expansion du rectangle englobant (relation_vals[7], mem +0x39c).
    /// Utilisée quand le rendu simplifié (ellipse) est actif. Valeurs : 0/10/21/24.
    /// REA 2026-12-27 : scratchpad/rea-formalism-modes-findings.md §5.
    #[serde(default = "default_marge_asso")]
    pub marge: i32,
    /// Flag de rendu (relation_vals[6], mem +0x3ac). Si != 0, force le rendu
    /// standard (RoundRect) même en mode « Asso simplifiée ».
    /// REA 2026-12-27 : scratchpad/rea-formalism-modes-findings.md §6.
    #[serde(default)]
    pub flag_rendu: i32,
    /// CStringList 1 du troisième texte : distingue `[]` de `[""]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot2_csl1_loo: Option<Vec<String>>,
    /// Forme complète des textes slots 0 et 2 tant que nom/commentaire sont inchangés.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub textes_loo: Option<TextesObjetLoo>,
}

fn default_largeur_asso() -> f32 { 120.0 }
fn default_hauteur_asso() -> f32 { 40.0 }
fn default_marge_asso() -> i32 { 10 }

impl Association {
    pub fn boite(&self) -> Boite {
        // REA 2026-12-27 : les minimums 100×50 distorsionnaient les associations
        // correctement dimensionnées (74×60 typique dans l'original) — ils
        // compensaient l'ancien bug demi-extents. Minimums réduits à 8 px.
        Boite {
            x: self.x,
            y: self.y,
            l: self.largeur.max(8.0),
            h: self.hauteur.max(8.0),
        }
    }
}
