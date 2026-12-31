//! Capture des chaînes CDrawArc régulières originales.
//! Responsabilité : conserver les corps, les textes, les propriétaires et
//! l'ordre de collection sans modifier la reconstruction sémantique.

use crate::domain::model::*;
use std::collections::{BTreeSet, HashMap};
use super::super::reader::Record;

#[allow(clippy::too_many_arguments)]
pub(crate) fn capture_regular_chain(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    id_relation: &HashMap<i32, u32>,
    arc_ids: &[i32],
    lien: &Lien,
) -> Option<RegularLinkLoo> {
    if arc_ids.is_empty() || arc_ids.iter().any(|&id| id == 0) { return None; }
    let arcs: BTreeSet<i32> = arc_ids.iter().copied().collect();
    if arcs.len() != arc_ids.len() { return None; }

    let record_de = |id: i32| -> Option<&Record> {
        par_id.get(&id).map(|&i| &records[i])
    };
    let mut ids = arcs.clone();
    for &aid in arc_ids {
        let arc = record_de(aid)?;
        if arc.classe != "CDrawArc" { return None; }
        for slot in 0..3 {
            let tid = arc.block[slot];
            if tid == 0 { continue; }
            let texte = record_de(tid)?;
            if texte.classe != "CDrawTexte" { return None; }
            ids.insert(tid);
        }
    }

    let mut bruts = Vec::new();
    let mut vus = BTreeSet::new();
    for rec in records {
        if !ids.contains(&rec.id) { continue; }
        if !vus.insert(rec.id) || rec.version != 51 || rec.corps_brut.len() < 104 {
            return None;
        }
        if (0..5).any(|k| rec.block[k] != 0 && !ids.contains(&rec.block[k])) {
            return None;
        }
        let brut = rec.block[5];
        let proprietaire = if brut == 0 {
            RegularLinkOwnerLoo::Aucun
        } else if ids.contains(&brut) {
            RegularLinkOwnerLoo::Segment(brut)
        } else if let Some(&eid) = id_entite.get(&brut) {
            RegularLinkOwnerLoo::Entite(eid)
        } else if let Some(&aid) = id_relation.get(&brut) {
            RegularLinkOwnerLoo::Association(aid)
        } else {
            RegularLinkOwnerLoo::Inconnu(brut)
        };
        if matches!(proprietaire, RegularLinkOwnerLoo::Inconnu(_))
            || (rec.classe == "CDrawTexte"
                && !matches!(proprietaire, RegularLinkOwnerLoo::Segment(_)))
        {
            return None;
        }
        bruts.push(RegularRecordLoo {
            id: rec.id,
            classe: rec.classe.clone(),
            corps: rec.corps_brut.clone(),
            block: rec.block,
            proprietaire,
            arc_point: rec.arc_point,
            arc_extra: rec.arc_extra,
        });
    }
    if bruts.len() != ids.len() { return None; }

    Some(RegularLinkLoo {
        version: 51,
        semantics: lien.semantique_loo(),
        records: bruts,
    })
}
