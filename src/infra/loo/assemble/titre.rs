//! Capture du propriétaire CDrawTitre et de ses trois CDrawTexte.

use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::textes::texte_affiche;

fn texte_slot<'a>(
    records: &'a [Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    slot: usize,
) -> Option<&'a Record> {
    let tid = rec.block[slot];
    if tid == 0 {
        return None;
    }
    let texte = records.get(par_id.get(&tid).copied()?)?;
    if texte.classe != "CDrawTexte" {
        return None;
    }
    Some(texte)
}

/// Retourne toujours le texte sémantique disponible, puis le bundle brut
/// uniquement si toute la structure source v47/v51 est exactement prise en charge.
pub(crate) fn capture_titre(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    blocks_ok: bool,
    titre_id: u32,
) -> (String, Option<TitreLoo>) {
    let slot0 = if blocks_ok { texte_slot(records, par_id, rec, 0) } else { None };
    let texte = slot0.map(texte_affiche).unwrap_or_default();
    if !blocks_ok || !version_source_titre_supportee(rec.version)
        || rec.classe != "CDrawTitre" || rec.corps_brut.len() != 220
    {
        return (texte, None);
    }
    let (Some(t0), Some(t1), Some(t2)) = (
        texte_slot(records, par_id, rec, 0),
        texte_slot(records, par_id, rec, 1),
        texte_slot(records, par_id, rec, 2),
    ) else {
        return (texte, None);
    };
    let sources = [t0, t1, t2];
    if sources.iter().any(|t| !version_source_titre_supportee(t.version) || t.corps_brut.len() < 592) {
        return (texte, None);
    }

    let Some(fond) = TitreFondLoo::depuis_corps(&rec.corps_brut) else {
        return (texte, None);
    };
    let brut = TitreLoo {
        version: rec.version,
        semantics: TitreSemanticsLoo {
            titre_id,
            flags: rec.titre_flags,
            rect: [
                rec.rect[0].min(rec.rect[2]),
                rec.rect[1].min(rec.rect[3]),
                rec.rect[0].max(rec.rect[2]),
                rec.rect[1].max(rec.rect[3]),
            ],
            style: rec.titre_style,
            texte: texte.clone(),
            fond,
        },
        owner: TitreOwnerLoo {
            id: rec.id,
            corps: rec.corps_brut.clone(),
            block: rec.block,
        },
        textes: sources.map(|t| TitreTexteLoo {
            id: t.id,
            corps: t.corps_brut.clone(),
            block: t.block,
            u4dc: t.u4dc,
            n_elements: t.elements.len() as i32,
        }),
    };
    let forme = match brut.valider_structure() {
        Ok(()) => Some(brut),
        Err(_) => None,
    };
    (texte, forme)
}
