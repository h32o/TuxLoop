//! Textes originaux attachés à une entité ou une association.

use serde::{Deserialize, Serialize};

/// Charge utile des textes slots 0 et 2, avec les valeurs sémantiques qui
/// conditionnent leur rejeu. Le nom court reste une donnée brute : le port ne
/// lui invente pas de règle d'édition. Le commentaire possède une valeur
/// sémantique séparée dans `Entite` et `Association`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextesObjetLoo {
    pub nom_source: String,
    pub slot0_csl1: Vec<String>,
    pub slot0_texte: String,
    pub commentaire_source: String,
    pub slot2_csl1: Vec<String>,
}
