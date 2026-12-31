//! Réparation au chargement des références de textes manquantes des arcs
//! CDrawArcContrainte. L'original construit, pour chaque slot dont le pointeur
//! de texte est nul ou non résolu, un CDrawTexte neuf avec une valeur par
//! défaut : « ??? » en slot 0, chaîne vide en slots 1 et 2. Chaque slot est
//! réparé indépendamment, sans test de rôle tête/queue, sans régénération
//! d'étiquette « A_C » et sans incrément du compteur d'étiquettes.
//!
//! Preuves REA : vtable CDrawArcContrainte+0x18 = 0x140099c90 → 0x1400b3840 ;
//! littéral ANSI « ??? » 0x1403dd234 (conversion 0x1400b3dec, construction
//! 0x1400b3e03, enregistrement 0x1400b3e1a) ; slots 1/2 : littéral vide
//! 0x1403c615a, index 1 en 0x1400b3ebd, index 2 en 0x1400b3f84. Les ids des
//! textes neufs sont alloués par FUN_140076c60, séparément du compteur
//! d'étiquettes doc+0x18c8. Le STORE (0x1400b3865) n'exécute pas ce bloc.
//!
//! Les corps synthétisés passent par `corps_texte_slot`, construction
//! identique à `push_texte` : octet pour octet les textes que l'original
//! produit lui-même (vérifié sur les 66 textes d'arcs de
//! Escartefigue_MCD1_DB2_ZOS.loo, bases et extras compris).

use std::collections::{HashMap, HashSet};
use super::super::reader::Record;
use super::ids::build_par_id;
use crate::infra::loo_write::corps_texte_slot;

/// Répare les références de textes manquantes ou non résolues des arcs
/// CDrawArcContrainte v51, slot par slot, avant l'indexation des ids.
///
/// Les références résolues sont préservées telles quelles, y compris les
/// textes vides existants. Une référence qui résout vers un record qui n'est
/// pas un CDrawTexte n'est PAS réparée : le capture existant échouera fermé et
/// retombera sur la régénération sémantique, comme avant. Sans blocs de
/// liaison valides, aucune réparation n'est tentée (tous les slots vaudraient
/// 0 et la réparation serait sans objet).
pub(crate) fn reparer_textes_manquants_arcs_contrainte(
    records: &mut Vec<Record>,
    blocks_ok: bool,
    warn: &mut Vec<String>,
) {
    if !blocks_ok { return; }
    let par_id: HashMap<i32, usize> = build_par_id(records);
    let max_id = records.iter().map(|r| r.id).max().unwrap_or(0).max(0);
    let mut utilises: HashSet<i32> = records.iter().map(|r| r.id).collect();
    // Une référence pendante doit le rester : ne jamais lui attribuer l'id
    // d'un texte synthétisé, sinon build_par_id la résoudrait rétroactivement
    // et modifierait un objet sans rapport avec l'arc réparé.
    for rec in records.iter() {
        utilises.extend(rec.block.iter().copied().filter(|&id| id != 0));
    }
    // Identifiants neufs au-dessus du maximum des records (l'original alloue
    // via FUN_140076c60, hors compteur d'étiquettes) ; jamais 0 (référence nulle).
    let mut prochain: i64 = max_id as i64 + 1;

    // Passe immutable : décider des réparations et construire les textes.
    let mut patchs: Vec<(usize, usize, i32)> = Vec::new();
    let mut ajouts: Vec<Record> = Vec::new();
    for (i, rec) in records.iter().enumerate() {
        if rec.classe != "CDrawArcContrainte" || rec.version != 51 { continue; }
        for slot in 0..3usize {
            let tid = rec.block[slot];
            let a_reparer = if tid == 0 {
                true
            } else {
                match par_id.get(&tid) {
                    None => true, // référence non résolue
                    Some(&j) if records[j].classe == "CDrawTexte" => false, // préservé
                    Some(_) => false, // mauvaise classe : échec fermé
                }
            };
            if !a_reparer { continue; }
            let nouvel_id = loop {
                if prochain > i32::MAX as i64 { break None; }
                let candidat = prochain as i32;
                prochain += 1;
                if utilises.insert(candidat) { break Some(candidat); }
            };
            let Some(nouvel_id) = nouvel_id else {
                warn.push(format!(
                    "arc de contrainte {} : identifiant libre épuisé, slot {} non réparé",
                    rec.id, slot));
                continue;
            };
            let defaut = if slot == 0 { "???" } else { "" };
            let mut texte = Record::new("CDrawTexte".to_string(), nouvel_id);
            texte.version = 51;
            texte.corps_brut = corps_texte_slot(nouvel_id, &[defaut.to_string()], slot as u16);
            texte.block = [0, 0, 0, 0, 0, rec.id];
            texte.csl1 = vec![defaut.to_string()];
            texte.u4dc = slot as u16;
            ajouts.push(texte);
            patchs.push((i, slot, nouvel_id));
        }
    }

    // Passe mutable : patcher les arcs puis ajouter les textes synthétisés.
    for (i, slot, nouvel_id) in patchs {
        let arc_id = records[i].id;
        records[i].block[slot] = nouvel_id;
        let defaut = if slot == 0 { "« ??? »" } else { "chaîne vide" };
        warn.push(format!(
            "arc de contrainte {arc_id} : texte du slot {slot} manquant ou non résolu, défaut {defaut} inséré"));
    }
    records.extend(ajouts);
}
