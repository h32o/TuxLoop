//! Textes originaux attachés à une contrainte d'intégrité.

use serde::{Deserialize, Serialize};
use super::textes::TextesObjetLoo;

/// Charge utile des textes d'une `CDrawContrainte`, avec les valeurs
/// sémantiques qui conditionnent leur rejeu. Le nom et le commentaire partagent
/// la politique des entités/associations ; le slot 1 porte aussi le type et le
/// script SQL. Les éléments bruts conservent notamment les champs inconnus du
/// port, sans les rejouer après un changement de type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextesContrainteLoo {
    pub textes_objet: TextesObjetLoo,
    pub type_source: i32,
    pub script_sql_source: String,
    pub slot1_csl1: Vec<String>,
    pub slot1_csl2: Vec<String>,
    pub slot1_v4d8: i32,
    pub slot1_texte: String,
    pub slot1_p458: i32,
    pub slot1_p45c: i32,
    pub slot1_u4dc: u16,
    pub slot1_n_elements: i32,
    /// Éléments originaux concaténés, dans leur ordre de sérialisation.
    pub slot1_elements: Vec<u8>,
}
