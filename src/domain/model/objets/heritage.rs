//! Héritage : parent, enfants, contrainte MERISE et propriétés des liens.

use serde::{Deserialize, Serialize};
use super::heritage_arc::ArcChainLoo;
use super::heritage_rect::HeritageRectLoo;
use super::heritage_slot1::HeritageSlot1Loo;

/// Un héritage : un parent, plusieurs enfants, avec sa contrainte MERISE
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Heritage {
    pub id: u32,
    /// Id .loo du triangle, utile pour résoudre les propriétaires des chaînes
    /// UML autonomes. None pour un héritage nouveau ou collé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loo_id: Option<i32>,
    pub parent_id: u32,
    pub enfants: Vec<u32>,
    /// X = exclusion, T = totalité, XT = exclusion totale, "" = aucune
    #[serde(default)]
    pub contrainte: ContrainteHeritage,
    /// Case « Migration de toutes les rubriques du surtype vers les sous-types »
    /// (i32 @+0x418 du CDrawHeritage, version ≥ 51 ; voir analysis/loo-format.md)
    #[serde(default)]
    pub migration_rubriques: bool,
    /// Nom de l'héritage (texte slot 0 du triangle, CStringList 1 : une entrée
    /// par ligne, jointes par « \n » dans le modèle)
    #[serde(default)]
    pub nom: String,
    /// Commentaire (texte slot 2, CStringList 1, une entrée par ligne)
    #[serde(default)]
    pub commentaire: String,
    /// Script SQL associé à l'héritage (texte slot 1, CStringList 2, une entrée
    /// par ligne) — boîte de dialogue « Héritage » de l'original
    #[serde(default)]
    pub script_sql: String,
    /// Position (texte slot 1, i32 @+0x4d8)
    #[serde(default)]
    pub position: i32,
    /// Dates OLE des champs 28/29 du texte central, rejouées seulement tant
    /// que l'identité source et toute la sémantique de l'héritage sont fraîches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot1_loo: Option<HeritageSlot1Loo>,
    /// RECT/rect2 du propriétaire, rejoués seulement pour une source v51
    /// fraîche et une translation pure commune aux deux rectangles.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect_loo: Option<HeritageRectLoo>,
    /// Géométrie connue obsolète après édition ou collage. Les anciens JSON
    /// sans ce marqueur conservent leur politique de rejeu historique.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub geometrie_loo_invalidee: bool,
    /// Forme du texte slot 2 quand le commentaire est vide : `[]` ou `[""]`.
    /// Ignorée dès que le commentaire est modifié.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot2_csl1_loo: Option<Vec<String>>,
    /// Propriétés du lien de chaque enfant (dialogue « Lien » sur les arcs
    /// d'héritage). Stockées dans les éléments genre 3 du texte block[1] de
    /// chaque segment CDrawArcHeritage (REA 2026-12-27).
    #[serde(default)]
    pub liens_enfants: Vec<HeritageLienProps>,
}

/// Propriétés du lien entre le triangle d'héritage et une entité enfant
/// (ou le parent). Dialogue « Lien » de l'original sur les arcs d'héritage.
/// Stockage .loo : élément genre 3 (champ 39=3) du texte block[1] (u4dc=1)
/// de chaque segment CDrawArcHeritage.
/// REA 2026-12-27 : scratchpad/rea-link-fields-findings.md §3.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HeritageLienProps {
    /// ID de l'entité concernée (enfant ou parent)
    pub entite_id: u32,
    /// Nom `A_H …` du texte slot 0 du premier arc de la chaîne.
    #[serde(default)]
    pub nom_arc: String,
    /// Élément genre 3 original, conservé tant que ses propriétés ne sont pas éditées.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element_loo: Option<Vec<u8>>,
    /// Chaîne originale complète. Elle évite d'inventer une orientation, des
    /// textes ou une longueur de chaîne qui ne sont pas universels dans les .loo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain_loo: Option<ArcChainLoo>,
    /// Case « Surtype de l'héritage » (champ 52, mem +0x114, direct).
    /// Coché = cette extrémité est le surtype/parent.
    #[serde(default)]
    pub surtype: bool,
    /// Expression du critère de spécialisation/généralisation
    /// (champ 53, mem +0x120, BOM). Remplace la zone Rôle quand Surtype est coché.
    #[serde(default)]
    pub expression: String,
    /// Lissage cassure (champ 55, mem +0x128, direct)
    #[serde(default)]
    pub lissage: bool,
    /// Afficher (champ 44, mem +0x12c, INVERSÉ : 0=coché)
    #[serde(default)]
    pub afficher: bool,
    /// Suffixer clés étrangères (champ 45, mem +0x130, INVERSÉ : 0=coché)
    #[serde(default)]
    pub suffixer: bool,
    /// Renommer clé étrangère (champ 46, mem +0x134, direct)
    #[serde(default)]
    pub renommer: bool,
}

impl HeritageLienProps {
    /// Régénère l'élément et la chaîne après une modification explicite.
    pub fn invalider_element_loo(&mut self) {
        self.element_loo = None;
        self.chain_loo = None;
    }
}

/// Les contraintes de participation d'un héritage (le pictogramme sous le parent)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ContrainteHeritage {
    #[default]
    Aucune,
    Exclusion,        // X
    Totalite,         // T
    ExclusionTotale,  // XT
}

impl ContrainteHeritage {
    pub fn affiche(&self) -> &'static str {
        match self {
            Self::Aucune => "",
            Self::Exclusion => "X",
            Self::Totalite => "T",
            Self::ExclusionTotale => "XT",
        }
    }
    pub const TOUS: &'static [ContrainteHeritage] = &[
        Self::Aucune, Self::Exclusion, Self::Totalite, Self::ExclusionTotale,
    ];
    pub fn nom(&self) -> &'static str {
        match self {
            Self::Aucune => "Aucune",
            Self::Exclusion => "X (exclusion)",
            Self::Totalite => "T (totalité)",
            Self::ExclusionTotale => "XT (exclusion totale)",
        }
    }
    /// Reconstitue depuis le code du .loo (champ 51 de l'élément du texte
    /// central de l'héritage) : 0 = aucune, 1 = X, 2 = T, 3 = XT — l'ordre des
    /// boutons radio de la boîte « Héritage » de l'original, vérifié sous Wine.
    pub fn depuis_code(c: i32) -> ContrainteHeritage {
        match c {
            1 => Self::Exclusion,
            2 => Self::Totalite,
            3 => Self::ExclusionTotale,
            _ => Self::Aucune,
        }
    }
}
