//! Capture du RECT sérialisé d'une CDrawContrainte.

use crate::domain::model::*;
use super::super::reader::Record;
use super::contrainte_textes::TextesContrainteCapture;

/// Conserve le RECT uniquement pour le layout v51 dont la lecture est prouvée
/// et lorsque les trois textes permettent un instantané sémantique fiable.
pub(crate) fn capture_rect_contrainte(
    rec: &Record,
    contrainte_id: u32,
    textes: &TextesContrainteCapture,
) -> Option<ContrainteRectLoo> {
    if rec.version != 51 || textes.textes_loo.is_none() {
        return None;
    }
    Some(ContrainteRectLoo {
        version: rec.version,
        semantics: ContrainteRectSemanticsLoo {
            contrainte_id,
            x: rec.rect[0],
            y: rec.rect[1],
            rayon: rec.style3[0],
            type_contrainte: textes.type_contrainte,
            nom: textes.nom.clone(),
            commentaire: textes.commentaire.clone(),
            script_sql: textes.script_sql.clone(),
        },
        rect: rec.contrainte_rect,
    })
}
