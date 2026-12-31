//! Métadonnées de persistance d'une boîte d'attributs `CDrawEntiteUML`.

use serde::{Deserialize, Serialize};

/// Une boîte UML appartient à une relation ; elle ne forme pas une entité
/// relationnelle indépendante dans la génération MLD/LDD.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UmlLoo {
    /// Identifiant modèle de la `CDrawRelation` parente, résolu après la lecture.
    pub parent: Option<u32>,
    /// Drapeaux `u16` stockés avant le rectangle de la boîte.
    pub flags: u16,
    /// CStringList 1 du troisième texte : distingue `[]` de `[""]`.
    pub troisieme_csl1: Vec<String>,
}
