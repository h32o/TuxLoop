//! Tri topologique des tables MLD, séparé de la dérivation relationnelle.

use super::derive::Table;
use std::collections::BTreeMap;

/// Tri topologique : une table n'est émise qu'après celles qu'elle référence.
/// À égalité, l'ordre du document (entités puis associations) est conservé.
pub(crate) fn tri_topologique(tables: Vec<Table>) -> Vec<Table> {
    let index: BTreeMap<String, usize> = tables
        .iter()
        .enumerate()
        .map(|(i, t)| (t.nom.clone(), i))
        .collect();
    let mut emis = vec![false; tables.len()];
    let mut ordre: Vec<usize> = Vec::new();
    loop {
        let mut progres = false;
        for i in 0..tables.len() {
            if emis[i] {
                continue;
            }
            let prets = tables[i]
                .deps
                .iter()
                .all(|d| d == &tables[i].nom || index.get(d).map(|&j| emis[j]).unwrap_or(true));
            if prets {
                emis[i] = true;
                ordre.push(i);
                progres = true;
            }
        }
        if ordre.len() == tables.len() {
            break;
        }
        if !progres {
            // cycle résiduel : émettre le reste dans l'ordre du document
            for i in 0..tables.len() {
                if !emis[i] {
                    ordre.push(i);
                }
            }
            break;
        }
    }
    ordre.into_iter().map(|i| tables[i].clone()).collect()
}
