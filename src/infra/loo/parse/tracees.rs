//! Illustrations tracées : reconstruction des chaînes de sommets
//! CDrawTrait/CDrawFleche en polylignes Ligne/Fleche.
//! Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::textes_attaches::capturer_textes_attaches;

pub(crate) fn assemble_tracees(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    blocks_ok: bool,
    doc: &mut Document,
    warn: &mut Vec<String>,
) {
    // --- illustrations tracées : chaînes de sommets CDrawTrait/CDrawFleche ---
    // Format établi par rétro-ingénierie (désassemblage + vérification pixel par
    // pixel sous Wine sur scratchpad/illus.loo) : chaque record est UN sommet,
    // lu dans l'extra CRattach de phase 2 ; les sommets sont chaînés par
    // m360 (slot 4) / m368 (slot 5). Une seule pointe de flèche par chaîne,
    // au dernier sommet.
    if blocks_ok {
        let mut vus: std::collections::HashSet<i32> = std::collections::HashSet::new();
        for rec in records.iter() {
            let est_trait = rec.classe == "CDrawTrait";
            let est_fleche = rec.classe == "CDrawFleche";
            if !est_trait && !est_fleche { continue; }
            if vus.contains(&rec.id) || rec.block[3] != 0 { continue; } // pas une tête (m360)
            let mut points: Vec<[f32; 2]> = Vec::new();
            let mut proprietaires: Vec<&Record> = Vec::new();
            let mut cour = rec.id;
            let mut garde = 0;
            loop {
                let Some(&i) = par_id.get(&cour) else { break };
                let r = &records[i];
                if r.classe != rec.classe { break; }
                if !vus.insert(r.id) { break; } // cycle
                match r.sommet {
                    Some([x, y]) => points.push([x as f32, y as f32]),
                    None => break,
                }
                proprietaires.push(r);
                garde += 1;
                if garde > 10000 { break; }
                let suiv = r.block[4]; // m368
                if suiv == 0 { break; }
                cour = suiv;
            }
            if points.len() >= 2 {
                let textes_attaches = match capturer_textes_attaches(
                    records, par_id, &proprietaires, blocks_ok,
                ) {
                    Ok(textes) => textes,
                    Err(erreur) => {
                        warn.push(format!(
                            "chaîne {} {} : {erreur} ; textes attachés non préservés",
                            rec.classe, rec.id,
                        ));
                        Vec::new()
                    }
                };
                let id = doc.next_id();
                if est_trait {
                    doc.illustrations.push(Illustration::Ligne { id, points, textes_attaches });
                } else {
                    doc.illustrations.push(Illustration::Fleche { id, points, textes_attaches });
                }
            } else if !points.is_empty() {
                warn.push(format!("chaîne {} à un seul sommet ignorée (id {})", rec.classe, rec.id));
            }
        }
    }
}
