//! Capture ciblée des CDrawTexte attachés aux tracés et aux Crayons.
//! Responsabilité : valider les deux sens des liaisons avant de conserver les
//! corps v51 ; les chaînes sans textes étendus gardent le chemin sémantique.

use crate::domain::model::{SommetTextesLoo, TexteAttacheLoo};
use std::collections::{HashMap, HashSet};
use super::super::reader::Record;

pub(crate) fn capturer_textes_attaches(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    proprietaires: &[&Record],
    blocks_ok: bool,
) -> Result<Vec<SommetTextesLoo>, String> {
    if !blocks_ok || proprietaires.is_empty() { return Ok(Vec::new()); }
    let etendus = proprietaires.iter().any(|rec| {
        rec.block[..3].iter().any(|&id| id != 0)
            && (rec.classe == "CDrawCrayon" || rec.block[3] != 0)
    });
    if !etendus { return Ok(Vec::new()); }

    let mut ids_proprietaires = HashSet::new();
    for rec in proprietaires {
        if rec.version != 51 {
            return Err(format!("propriétaire {} : layout v{} non rejouable", rec.id, rec.version));
        }
        if rec.id == 0 || !ids_proprietaires.insert(rec.id) {
            return Err(format!("propriétaire {} : identifiant nul ou dupliqué", rec.id));
        }
    }

    let mut ids_textes = HashSet::new();
    let mut sommets = Vec::with_capacity(proprietaires.len());
    for rec in proprietaires {
        let mut slots: [Option<TexteAttacheLoo>; 3] = [None, None, None];
        for slot in 0..3 {
            let id = rec.block[slot];
            if id == 0 { continue; }
            let Some(&index) = par_id.get(&id) else {
                return Err(format!("propriétaire {} slot {slot} : texte {id} absent", rec.id));
            };
            let texte = &records[index];
            if texte.classe != "CDrawTexte" || texte.version != 51 || texte.id != id {
                return Err(format!("propriétaire {} slot {slot} : record {id} invalide", rec.id));
            }
            if texte.block[..5].iter().any(|&v| v != 0) || texte.block[5] != rec.id {
                return Err(format!("propriétaire {} slot {slot} : backlink {id} invalide", rec.id));
            }
            if texte.corps_brut.len() < 104 {
                return Err(format!("propriétaire {} slot {slot} : corps {id} sans id", rec.id));
            }
            if !ids_textes.insert(id) {
                return Err(format!("propriétaire {} slot {slot} : id {id} dupliqué", rec.id));
            }
            if ids_proprietaires.contains(&id) {
                return Err(format!("propriétaire {} slot {slot} : id {id} partagé", rec.id));
            }
            slots[slot] = Some(TexteAttacheLoo {
                version: texte.version,
                id,
                corps: texte.corps_brut.clone(),
                block: texte.block,
            });
        }
        sommets.push(SommetTextesLoo { proprietaire_id: rec.id, slots });
    }
    Ok(sommets)
}
