//! Lien : patte entre une entité et une association, avec ses cardinalités.

use serde::{Deserialize, Serialize};
use crate::domain::model::types::Cardinalite;
use super::regular_link::{RegularLinkLayout, RegularLinkLoo, RegularLinkSemantics};

/// Un lien : patte entre une entité et une association.
/// Deux cardinalités, une à chaque extrémité (comme Looping).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lien {
    pub id: u32,
    pub entite_id: u32,
    pub association_id: u32,
    /// Cardinalité côté entité
    #[serde(default)]
    pub card_entite: Cardinalite,
    /// Cardinalité côté association
    #[serde(default)]
    pub card_asso: Cardinalite,
    /// Points de cassure canoniques, toujours dans l'ordre entité → association.
    /// Format .loo : arcs CDrawArc chaînés par block[3]/block[4], coordonnées
    /// dans le CRattach de phase 2 (drapeau=0, x, y). Voir analysis/loo-format.md.
    #[serde(default)]
    pub points: Vec<[f32; 2]>,
    /// Libellé de rôle (visible sur le canvas si role_afficher).
    /// Stocké dans un CDrawTexte label de l'arc (BOM UTF-16LE).
    #[serde(default)]
    pub role_libelle: String,
    /// Afficher le libellé de rôle sur le canvas.
    #[serde(default)]
    pub role_afficher: bool,
    /// Case « Identifiant relatif » (visible quand card_entite = 1,1).
    #[serde(default)]
    pub identifiant_relatif: bool,
    /// Cardinalité minimale personnalisée (remplace 0/1 si Some).
    #[serde(default)]
    pub card_min: Option<u32>,
    /// Cardinalité maximale personnalisée (remplace 1/n si Some).
    #[serde(default)]
    pub card_max: Option<u32>,
    /// Suffixer les clés étrangères avec le nom de rôle.
    #[serde(default)]
    pub suffixer_cles: bool,
    /// Renommer la clé étrangère avec le libellé de rôle.
    #[serde(default)]
    pub renommer_cle: bool,
    /// Lissage cassure : rendu en courbe lissée aux points de pliure
    /// (champ 55, mem +0x128, de l'élément genre 1 — direct, 1=ON).
    /// REA 2026-12-27 : scratchpad/rea-lissage-findings.md.
    #[serde(default)]
    pub lissage: bool,
    /// Orientation et étiquette d'origine, conservées dans le repli sémantique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout_loo: Option<RegularLinkLayout>,
    /// Chaîne v51 originale rejouée seulement si la sémantique est inchangée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain_loo: Option<RegularLinkLoo>,
}

impl Lien {
    pub(crate) fn semantique_loo(&self) -> RegularLinkSemantics {
        RegularLinkSemantics {
            entite_id: self.entite_id,
            association_id: self.association_id,
            card_entite: self.card_entite,
            card_asso: self.card_asso,
            points: self.points.clone(),
            role_libelle: self.role_libelle.clone(),
            role_afficher: self.role_afficher,
            identifiant_relatif: self.identifiant_relatif,
            card_min: self.card_min,
            card_max: self.card_max,
            suffixer_cles: self.suffixer_cles,
            renommer_cle: self.renommer_cle,
            lissage: self.lissage,
            layout: self.layout_loo.clone().unwrap_or_default(),
        }
    }
}
