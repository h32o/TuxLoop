//! Chaînes brutes d'arcs d'une contrainte d'intégrité.
//! Responsabilité : conserver les paires originales et leurs propriétaires
//! sans figer les ids du fichier ni inventer la sémantique des champs inconnus.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContrainteCibleGenreLoo {
    Entite,
    Association,
}

/// Cible résolue vers le modèle, avec son type pour lever l'ambiguïté des ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContrainteCibleLoo {
    pub id: u32,
    pub genre: ContrainteCibleGenreLoo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContrainteArcProprietaireLoo {
    /// La contrainte propriétaire de toute la chaîne sémantique.
    Contrainte,
    /// L'entité ou l'association cible de cette paire.
    Cible,
    /// Un arc de la même paire, parent d'un texte.
    Segment(i32),
}

/// Un arc ou un texte de la paire, dans l'ordre de la collection source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrainteArcRecordLoo {
    pub id: i32,
    pub classe: String,
    /// Corps de phase 1 complet ; l'id à l'offset 100 est patché à l'écriture.
    pub corps: Vec<u8>,
    pub block: [i32; 6],
    pub proprietaire: ContrainteArcProprietaireLoo,
    pub arc_point: Option<[i32; 2]>,
    /// CRattach original complet, prioritaire sur arc_point à la réémission.
    #[serde(default)]
    pub arc_extra: Option<[u8; 14]>,
}

/// Une paire d'arcs et ses six textes, avec sa cible typée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrainteArcLienLoo {
    pub cible: ContrainteCibleLoo,
    pub records: Vec<ContrainteArcRecordLoo>,
}

/// Instantané sémantique conditionnant le rejeu de toutes les paires.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrainteArcsSemanticsLoo {
    pub contrainte_id: u32,
    pub cibles: Vec<ContrainteCibleLoo>,
}

/// Chaînes originales d'une contrainte, rejouées seulement si cet instantané
/// est identique à l'état courant du modèle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrainteArcsLoo {
    pub version: i32,
    pub semantics: ContrainteArcsSemanticsLoo,
    pub liens: Vec<ContrainteArcLienLoo>,
}
