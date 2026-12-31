//! Walk de la collection MFC : compteur de records, tags de classes et corps.
//! Un walk partiel non vide continue (walk_ok = false) ; seul un walk vide est
//! une erreur fatale. Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use std::collections::HashMap;
use super::super::reader::{Reader, Record, parse_corps};

pub(crate) struct Collection {
    pub(crate) records: Vec<Record>,
    pub(crate) walk_ok: bool,
}

pub(crate) fn parse_collection(r: &mut Reader, version: i32, warn: &mut Vec<String>) -> Result<Collection, String> {
    // --- collection ---
    let Some(n_records) = r.write_count() else {
        return Err(format!(
            "collection illisible à {:#x} : compteur de records introuvable (fichier tronqué ou format différent)",
            r.pos
        ));
    };

    // --- walk exact des records ---
    // counter en u32 : un u16 déborde à 65536 records (fichiers volumineux).
    // L'index de classe tient dans 15 bits dans le tag (0x8000|idx), mais le
    // compteur partagé monte avec chaque record — d'où u32 pour éviter le wrap.
    let mut classes: HashMap<u32, String> = HashMap::new();
    let mut counter: u32 = 1;
    let mut records: Vec<Record> = Vec::new();
    let mut walk_ok = true;
    for _record_idx in 0..n_records {
        let Some(tag) = r.u16() else { walk_ok = false; break };
        let classe: String = if tag == 0xFFFF {
            let Some(_schema) = r.u16() else { walk_ok = false; break };
            let Some(len) = r.u16() else { walk_ok = false; break };
            let Some(nom) = r.raw(len as usize) else { walk_ok = false; break };
            let nom = String::from_utf8_lossy(nom).to_string();
            classes.insert(counter, nom.clone());
            counter += 1;
            nom
        } else if tag & 0x8000 != 0 {
            let idx = (tag & 0x7FFF) as u32;
            match classes.get(&idx) {
                Some(c) => c.clone(),
                None => {
                    warn.push(format!("tag de classe inconnu {tag:#06x} à {:#x}", r.pos - 2));
                    walk_ok = false;
                    break;
                }
            }
        } else {
            // référence d'objet ou NULL : pas de corps, pas de numéro consommé
            continue;
        };
        counter += 1; // l'objet consomme un numéro du compteur partagé
        match parse_corps(r, &classe, warn) {
            Some(rec) => records.push(rec),
            None => {
                walk_ok = false;
                break;
            }
        }
    }
    if !walk_ok {
        let msg = format!(
            "walk interrompu à {:#x} : {} records sur {} lus (version format={version})",
            r.pos, records.len(), n_records);
        warn.push(msg.clone());
        // Échec critique si aucun record n'a pu être lu : l'utilisateur verrait
        // un canevas vide sans explication. On remonte une erreur explicite.
        if records.is_empty() && n_records > 0 {
            return Err(msg);
        }
    }

    Ok(Collection { records, walk_ok })
}
