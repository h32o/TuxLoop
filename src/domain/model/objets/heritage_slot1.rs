use serde::{Deserialize, Serialize};
use super::heritage::Heritage;
use super::heritage_semantics::HeritageSemanticsLoo;

/// Champs 28 et 29 du seul élément genre 0 du texte slot 1. Chaque champ est
/// un struct de 12 octets (statut i32 puis double OLE Automation) ; les deux
/// valeurs sont conservées dans leur ordre de sérialisation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeritageSlot1Loo {
    pub version: i32,
    pub semantics: HeritageSemanticsLoo,
    pub dates: [u8; 24],
}

impl HeritageSlot1Loo {
    /// Le bundle central est requis pour considérer la géométrie associée fraîche.
    pub fn frais(&self, h: &Heritage) -> bool {
        self.version == 51
            && HeritageSemanticsLoo::depuis_heritage(h).as_ref() == Some(&self.semantics)
    }
}
