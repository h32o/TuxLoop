//! Instantané sémantique partagé par les métadonnées brutes d'un héritage.
//! Responsabilité : identifier la source et détecter toute édition qui rend
//! obsolètes les dates du texte central ou la géométrie du propriétaire.

use serde::{Deserialize, Serialize};
use super::heritage::{ContrainteHeritage, Heritage, HeritageLienProps};

/// Partie sémantique d'un lien, sans ses charges brutes de chaîne ou d'élément.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeritageLienSemanticsLoo {
    pub entite_id: u32,
    pub nom_arc: String,
    pub surtype: bool,
    pub expression: String,
    pub lissage: bool,
    pub afficher: bool,
    pub suffixer: bool,
    pub renommer: bool,
}

impl From<&HeritageLienProps> for HeritageLienSemanticsLoo {
    fn from(p: &HeritageLienProps) -> Self {
        Self {
            entite_id: p.entite_id,
            nom_arc: p.nom_arc.clone(),
            surtype: p.surtype,
            expression: p.expression.clone(),
            lissage: p.lissage,
            afficher: p.afficher,
            suffixer: p.suffixer,
            renommer: p.renommer,
        }
    }
}

/// Instantané capturé à la lecture. L'identité source et toutes les valeurs
/// sémantiques empêchent le rejeu dans un héritage copié ou modifié.
/// Les positions des rectangles sont volontairement exclues : un déplacement
/// pur les translate sans changer cette sémantique.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeritageSemanticsLoo {
    pub heritage_id: u32,
    pub loo_id: i32,
    pub parent_id: u32,
    pub enfants: Vec<u32>,
    pub contrainte: ContrainteHeritage,
    pub migration_rubriques: bool,
    pub nom: String,
    pub commentaire: String,
    pub script_sql: String,
    pub position: i32,
    pub liens_enfants: Vec<HeritageLienSemanticsLoo>,
}

impl HeritageSemanticsLoo {
    pub fn depuis_heritage(h: &Heritage) -> Option<Self> {
        Some(Self {
            heritage_id: h.id,
            loo_id: h.loo_id?,
            parent_id: h.parent_id,
            enfants: h.enfants.clone(),
            contrainte: h.contrainte,
            migration_rubriques: h.migration_rubriques,
            nom: h.nom.clone(),
            commentaire: h.commentaire.clone(),
            script_sql: h.script_sql.clone(),
            position: h.position,
            liens_enfants: h.liens_enfants.iter().map(HeritageLienSemanticsLoo::from).collect(),
        })
    }
}

impl Heritage {
    /// Une édition explicite régénère les données dans l'original, même si
    /// l'utilisateur rétablit ensuite la valeur affichée précédente. Les deux
    /// familles de métadonnées sont donc invalidées ensemble.
    pub fn invalider_semantique_loo(&mut self) {
        self.slot1_loo = None;
        self.rect_loo = None;
        self.geometrie_loo_invalidee = true;
    }

    /// Un déplacement ou redimensionnement d'une entité participante ne change
    /// pas les dates du dialogue, mais rend incertaine la géométrie figée.
    pub fn invalider_rect_loo(&mut self) {
        self.rect_loo = None;
        self.geometrie_loo_invalidee = true;
    }
}
