//! Sérialisation finale d'un document en fichier .loo version 51.
//! Responsabilité : orchestrer les passes de planification puis l'assemblage.
//! Extrait de infra/loo_write.rs le 2026-12-27 (refactoring SOLID), puis découpé
//! le 2026-12-27 : chaque passe vit dans `serialize/`.
//! L'ordre d'exécution de `serialize` est contractuel : les ids, l'ordre des
//! records, les index de classes et l'ordre des avertissements en dépendent.

use crate::domain::model::*;
use super::plan::Plan;

mod cibles;
mod textes_objets;
mod contrainte_textes;
mod contrainte_arcs;
mod contrainte_rect;
mod titre;
mod entites;
mod associations;
mod liens;
mod regular_chain;
#[cfg(test)]
mod regular_chain_tests;
#[cfg(test)]
mod slot2_tests;
mod heritage;
mod heritage_slot1;
mod heritage_rect;
mod heritage_arc;
mod illustrations;
mod illustration_textes;
mod assemblage;

use assemblage::assemble_file;
use associations::plan_associations;
use entites::{patch_parents_uml, plan_entites};
use heritage::plan_heritages;
use heritage_arc::plan_chaines_uml;
use illustrations::plan_illustrations;
use liens::plan_liens;

/// Sérialise le document en fichier .loo (version 51).
/// Renvoie les octets et les avertissements (illustrations non écrites, etc.).
pub fn serialize(doc: &Document) -> (Vec<u8>, Vec<String>) {
    let mut plan = Plan::new();
    // Ordre contractuel : ne pas réordonner ces passes.
    plan_entites(&doc.entites, &mut plan);
    plan_associations(&doc.associations, &mut plan);
    patch_parents_uml(&mut plan);
    plan_liens(&doc.liens, &mut plan);
    plan_heritages(doc, &mut plan);
    plan_chaines_uml(doc, &mut plan);
    plan_illustrations(&doc.illustrations, &mut plan);
    assemble_file(doc, plan)
}
