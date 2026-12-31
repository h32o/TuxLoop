//! Assemblage des liens entre contraintes et entités/associations.
use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;

/// Assemble les liens d'une CDrawContrainte vers les entités/associations
/// via les paires d'arcs CDrawArcContrainte jumeaux.
///
/// Structure observée (sonde p9_multi.loo) : chaque lien est une paire d'arcs
/// CDrawArcContrainte jumeaux (référencés par block[3]/block[4]). L'un des arcs
/// a pour propriétaire (block[5]) la CDrawContrainte, l'autre a pour propriétaire
/// l'entité ou l'association liée.
pub(crate) fn assemble_contrainte_liens(
    records: &[Record],
    id_entite: &HashMap<i32, u32>,
    id_relation: &HashMap<i32, u32>,
    id_contrainte: &HashMap<i32, u32>,
    doc: &mut Document,
) {
    // index id .loo → (jumeau, propriétaire) pour les arcs contrainte
    let mut arcs: HashMap<i32, (i32, i32)> = HashMap::new();
    // Ordre de première apparition dans le fichier, pas l'ordre de hachage
    // (déterminisme 2026-12-27) ; ids dupliqués parcourus une seule fois.
    let mut ordre: Vec<i32> = Vec::new();
    for rec in records.iter() {
        if rec.classe != "CDrawArcContrainte" { continue; }
        let jumeau = if rec.block[3] != 0 { rec.block[3] } else { rec.block[4] };
        if !arcs.contains_key(&rec.id) { ordre.push(rec.id); }
        arcs.insert(rec.id, (jumeau, rec.block[5]));
    }
    let mut vus: Vec<(i32, i32)> = Vec::new();
    for id in &ordre {
        let (jumeau, propriet) = &arcs[id];
        if *jumeau == 0 || vus.contains(&(*id, *jumeau)) || vus.contains(&(*jumeau, *id)) {
            continue;
        }
        vus.push((*id, *jumeau));
        let Some((jumeau2, propriet2)) = arcs.get(jumeau) else { continue };
        if *jumeau2 != *id { continue; }
        // l'un des propriétaires doit être une contrainte, l'autre une entité/association
        let (ct_id, cible_id) = if id_contrainte.contains_key(propriet) {
            (*propriet, *propriet2)
        } else if id_contrainte.contains_key(propriet2) {
            (*propriet2, *propriet)
        } else {
            continue;
        };
        let Some(&ct_model) = id_contrainte.get(&ct_id) else { continue };
        // résoudre la cible en id modèle
        let cible_model = id_entite.get(&cible_id).or_else(|| id_relation.get(&cible_id));
        let Some(&cible_model) = cible_model else { continue };
        // ajouter le lien à la contrainte
        for ill in doc.illustrations.iter_mut() {
            if let Illustration::Contrainte { id, liens, .. } = ill {
                if *id == ct_model && !liens.contains(&cible_model) {
                    liens.push(cible_model);
                }
            }
        }
    }
}
