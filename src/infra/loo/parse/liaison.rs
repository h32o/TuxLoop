//! Lecture des blocs de liaison (phase 2) : 6×i32 par record, extras CRattach
//! des arcs et des sommets CDrawTrait/CDrawFleche. Aucun retour en arrière ;
//! en cas d'échec, tous les blocs sont mis à zéro et les liens ne sont pas
//! reconstruits. Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use super::super::reader::{Reader, Record};

/// Renvoie `blocks_ok`.
pub(crate) fn parse_liaison(
    r: &mut Reader,
    records: &mut [Record],
    walk_ok: bool,
    file_len: usize,
    warn: &mut Vec<String>,
) -> bool {
    // --- blocs de liaison (phase 2) ---
    let mut blocks_ok = walk_ok;
    if blocks_ok {
        for rec in records.iter_mut() {
            for k in 0..6 {
                match r.i32() {
                    Some(v) => rec.block[k] = v,
                    None => { blocks_ok = false; break; }
                }
            }
            if !blocks_ok { break; }
            if rec.is_arc {
                // CRattach 14 o : u16 drapeau + x + y + i32 0.
                // drapeau=0 → point de cassure avec coordonnées (x,y) ;
                // drapeau=1 → extrémité normale. Les arcs UML peuvent porter
                // la sentinelle (-9999,-9999) : le brut complet est conservé.
                let Some(extra) = r.raw(14) else { blocks_ok = false; break };
                rec.arc_extra = Some(extra.try_into().unwrap());
                let drapeau = u16::from_le_bytes([extra[0], extra[1]]);
                if drapeau == 0 {
                    let x = i32::from_le_bytes([extra[2], extra[3], extra[4], extra[5]]);
                    let y = i32::from_le_bytes([extra[6], extra[7], extra[8], extra[9]]);
                    rec.arc_point = Some([x, y]);
                }
            } else if rec.classe == "CDrawTrait" || rec.classe == "CDrawFleche" {
                // extra CRattach (14 o) : u16 drapeau + sommet (x, y) + i32 0.
                // Chaque record CDrawTrait/CDrawFleche est UN sommet de la
                // polyligne ; les sommets sont chaînés par m360/m368 (slots 4/5).
                let Some(_drapeau) = r.u16() else { blocks_ok = false; break };
                let Some(x) = r.i32() else { blocks_ok = false; break };
                let Some(y) = r.i32() else { blocks_ok = false; break };
                if r.i32().is_none() { blocks_ok = false; break; }
                rec.sommet = Some([x, y]);
            }
        }
        if blocks_ok && r.pos != file_len {
            // des octets résiduels : les blocs ne sont pas alignés
            blocks_ok = false;
        }
    }
    if !blocks_ok {
        warn.push("blocs de liaison illisibles : liens et héritages non reconstruits".into());
        for rec in records.iter_mut() { rec.block = [0; 6]; }
    }
    blocks_ok
}
