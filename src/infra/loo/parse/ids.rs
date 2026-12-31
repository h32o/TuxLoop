//! Index de correspondance entre ids .loo et ids modèle.
//! Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use std::collections::HashMap;
use super::super::reader::Record;

/// id .loo → id modèle, par catégorie d'objet.
pub(crate) struct ModelIds {
    pub(crate) id_entite: HashMap<i32, u32>,
    pub(crate) id_relation: HashMap<i32, u32>,
    pub(crate) id_contrainte: HashMap<i32, u32>,
    pub(crate) id_cif: HashMap<i32, u32>,
}

impl ModelIds {
    pub(crate) fn nouveau() -> Self {
        Self {
            id_entite: HashMap::new(),
            id_relation: HashMap::new(),
            id_contrainte: HashMap::new(),
            id_cif: HashMap::new(),
        }
    }
}

/// Index id .loo → index de record. En cas d'id dupliqué, le dernier gagne.
pub(crate) fn build_par_id(records: &[Record]) -> HashMap<i32, usize> {
    let mut par_id: HashMap<i32, usize> = HashMap::new();
    for (i, rec) in records.iter().enumerate() {
        par_id.insert(rec.id, i);
    }
    par_id
}
