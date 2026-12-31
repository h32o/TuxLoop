//! Textes attachés aux illustrations tracées, conservés dans leur layout v51.
//! Responsabilité : porter les corps et liens originaux sans les confondre avec
//! les textes sémantiques régénérés pour les nouveaux objets.

use serde::{Deserialize, Serialize};

/// Un CDrawTexte original et son bloc de liaison.
/// L'id du corps est patché lors de la réémission ; les autres octets restent intacts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TexteAttacheLoo {
    pub version: i32,
    pub id: i32,
    pub corps: Vec<u8>,
    pub block: [i32; 6],
}

/// Les trois emplacements de texte d'un sommet ou d'un Crayon original.
/// `proprietaire_id` est l'id source, utile à la validation et au remappage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SommetTextesLoo {
    pub proprietaire_id: i32,
    pub slots: [Option<TexteAttacheLoo>; 3],
}
