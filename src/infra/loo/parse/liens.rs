//! Phase de liaison : reconstruction des liens entité↔association, des
//! héritages, des liens de contraintes et des liens CIF (si blocks_ok).
//! L'ordre des cinq appels est contractuel. Extrait de parse.rs le
//! 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::super::assemble::{assemble_liens, assemble_heritages, assemble_chaines_uml,
    assemble_contrainte_liens, assemble_contrainte_arcs, assemble_cif_liens};
use super::ids::ModelIds;

pub(crate) fn assemble_phase_liens(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    ids: &ModelIds,
    blocks_ok: bool,
    doc: &mut Document,
    warn: &mut Vec<String>,
) {
    // --- liens : paires d'arcs CDrawArc jumeaux ---
    if blocks_ok {
        assemble_liens(records, par_id, &ids.id_entite, &ids.id_relation, doc, warn);
        assemble_heritages(records, par_id, &ids.id_entite, doc, warn);
        assemble_chaines_uml(records, par_id, &ids.id_entite, doc, warn);
        assemble_contrainte_liens(records, &ids.id_entite, &ids.id_relation, &ids.id_contrainte, doc);
        assemble_contrainte_arcs(records, par_id, &ids.id_entite, &ids.id_relation,
            &ids.id_contrainte, doc, warn);
        assemble_cif_liens(records, par_id, &ids.id_entite, &ids.id_relation, &ids.id_cif, doc);
    }
}
