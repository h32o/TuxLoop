//! Capture bornée du texte central d'un CDrawHeritage, sans reconstruire les
//! champs opaques de son élément CUnParametre.

use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::super::extraire_dates_v51;

pub(crate) fn capture_slot1_heritage(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    h: &Heritage,
) -> Option<HeritageSlot1Loo> {
    if rec.version != 51 || h.loo_id != Some(rec.id) {
        return None;
    }
    let id_texte = *rec.block.get(1)?;
    if id_texte == 0 {
        return None;
    }
    let texte = records.get(par_id.get(&id_texte).copied()?)?;
    if texte.classe != "CDrawTexte"
        || texte.version != 51
        || texte.block.get(5).copied() != Some(rec.id)
        || texte.u4dc != 1
        || texte.elements.len() != 1
    {
        return None;
    }
    let element = &texte.elements[0];
    if element.d4 != 0
        || !(0..=3).contains(&element.m110)
        || ContrainteHeritage::depuis_code(element.m110) != h.contrainte
    {
        return None;
    }

    Some(HeritageSlot1Loo {
        version: rec.version,
        semantics: HeritageSemanticsLoo::depuis_heritage(h)?,
        dates: extraire_dates_v51(&element.brut)?,
    })
}
