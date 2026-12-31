//! Assemblage des liens CIF vers les entités et associations.
use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;

/// Assemble les liens CIF (CDrawArcCif) vers les entités/associations.
/// Format REA 2026-12-27 : scratchpad/rea-cif-findings.md §2.
/// Chaque lien = chaîne de 2 arcs CDrawArcCif (block[3]/block[4]).
/// Le marqueur genre 4 (champ 39=4) du texte block[1] de l'arc de tête porte :
/// champ 51=type, champ 52=rôle (1=entité, 0=association), champ 55=lissage.
pub(crate) fn assemble_cif_liens(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    id_relation: &HashMap<i32, u32>,
    id_cif: &HashMap<i32, u32>,
    doc: &mut Document,
) {
    // index id .loo → (jumeau, propriétaire, label block[1]) pour les arcs CIF
    let mut arcs: HashMap<i32, (i32, i32, i32)> = HashMap::new();
    // Ordre de première apparition dans le fichier, pas l'ordre de hachage
    // (déterminisme 2026-12-27) ; ids dupliqués parcourus une seule fois.
    let mut ordre: Vec<i32> = Vec::new();
    for rec in records.iter() {
        if rec.classe != "CDrawArcCif" { continue; }
        let jumeau = if rec.block[3] != 0 { rec.block[3] } else { rec.block[4] };
        if !arcs.contains_key(&rec.id) { ordre.push(rec.id); }
        arcs.insert(rec.id, (jumeau, rec.block[5], rec.block[1]));
    }
    let mut vus: Vec<(i32, i32)> = Vec::new();
    for id in &ordre {
        let (jumeau, propriet, label1) = &arcs[id];
        if *jumeau == 0 || vus.contains(&(*id, *jumeau)) || vus.contains(&(*jumeau, *id)) {
            continue;
        }
        vus.push((*id, *jumeau));
        let Some((jumeau2, propriet2, label1_b)) = arcs.get(jumeau) else { continue };
        if *jumeau2 != *id { continue; }
        // l'un des propriétaires doit être un CIF, l'autre une entité/association
        let (cif_id, cible_id, label_marqueur) = if id_cif.contains_key(propriet) {
            (*propriet, *propriet2, *label1)
        } else if id_cif.contains_key(propriet2) {
            (*propriet2, *propriet, *label1_b)
        } else {
            continue;
        };
        let Some(&cif_model) = id_cif.get(&cif_id) else { continue };
        // rôle : champ 52 du marqueur genre 4 (1=entité, 0=association)
        let mut est_entite = id_entite.contains_key(&cible_id);
        let mut lissage = false;
        if label_marqueur != 0 {
            if let Some(&i) = par_id.get(&label_marqueur) {
                let t = &records[i];
                if t.classe == "CDrawTexte" {
                    for el in &t.elements {
                        if el.d4 == 4 {
                            est_entite = el.m114 != 0;
                            lissage = el.lissage != 0;
                        }
                    }
                }
            }
        }
        let Some(&cible_model) = id_entite.get(&cible_id).or_else(|| id_relation.get(&cible_id)) else { continue };
        // ajouter le lien au CIF
        for ill in doc.illustrations.iter_mut() {
            if let Illustration::Cif { id, liens, .. } = ill {
                if *id == cif_model {
                    liens.push(CifLien {
                        cible_id: cible_model,
                        est_entite,
                        points: Vec::new(),
                        lissage,
                    });
                }
            }
        }
    }
}
