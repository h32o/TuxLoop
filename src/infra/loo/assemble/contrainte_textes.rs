//! Capture des trois textes attachés à une CDrawContrainte.

use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::textes::texte_affiche;

pub(crate) struct TextesContrainteCapture {
    pub(crate) nom: String,
    pub(crate) commentaire: String,
    pub(crate) script_sql: String,
    pub(crate) type_contrainte: i32,
    pub(crate) textes_loo: Option<TextesContrainteLoo>,
}

fn texte_slot<'a>(
    records: &'a [Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    slot: usize,
) -> Option<&'a Record> {
    let tid = rec.block[slot];
    if tid == 0 { return None; }
    let texte = records.get(par_id.get(&tid).copied()?)?;
    if texte.classe != "CDrawTexte" { return None; }
    Some(texte)
}

/// Lit les valeurs sémantiques sans injecter de défaut et conserve les formes
/// brutes des trois slots lorsqu'ils sont tous présents et bien typés.
pub(crate) fn capture_textes_contrainte(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    blocks_ok: bool,
) -> TextesContrainteCapture {
    let slot0 = if blocks_ok { texte_slot(records, par_id, rec, 0) } else { None };
    let slot1 = if blocks_ok { texte_slot(records, par_id, rec, 1) } else { None };
    let slot2 = if blocks_ok { texte_slot(records, par_id, rec, 2) } else { None };

    let nom = slot0.map(texte_affiche).unwrap_or_default();
    let commentaire = slot2.map(texte_affiche).unwrap_or_default();
    let script_sql = slot1.map(|t| t.csl2.join("\n")).unwrap_or_default();
    let type_contrainte = slot1
        .and_then(|t| t.elements.first())
        .map(|e| e.m110)
        .unwrap_or(0);

    let textes_loo = match (slot0, slot1, slot2) {
        (Some(t0), Some(t1), Some(t2)) => {
            let mut elements = Vec::new();
            for element in &t1.elements {
                elements.extend_from_slice(&element.brut);
            }
            Some(TextesContrainteLoo {
                textes_objet: TextesObjetLoo {
                    nom_source: nom.clone(),
                    slot0_csl1: t0.csl1.clone(),
                    slot0_texte: t0.texte.clone(),
                    commentaire_source: commentaire.clone(),
                    slot2_csl1: t2.csl1.clone(),
                },
                type_source: type_contrainte,
                script_sql_source: script_sql.clone(),
                slot1_csl1: t1.csl1.clone(),
                slot1_csl2: t1.csl2.clone(),
                slot1_v4d8: t1.v4d8,
                slot1_texte: t1.texte.clone(),
                slot1_p458: t1.p458,
                slot1_p45c: t1.p45c,
                slot1_u4dc: t1.u4dc,
                slot1_n_elements: t1.elements.len() as i32,
                slot1_elements: elements,
            })
        }
        _ => None,
    };

    TextesContrainteCapture {
        nom,
        commentaire,
        script_sql,
        type_contrainte,
        textes_loo,
    }
}
