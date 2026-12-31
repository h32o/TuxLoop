//! Textes libres (CDrawTexte sans parent, position propre) → illustrations Texte.
//! Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use super::super::reader::Record;
use super::super::assemble::texte_affiche;

pub(crate) fn assemble_textes_libres(records: &[Record], doc: &mut Document) {
    // --- textes libres (parent nul, position propre) → illustrations ---
    for rec in records.iter() {
        if rec.classe != "CDrawTexte" { continue; }
        if rec.block[5] != 0 { continue; } // a un parent : traité ailleurs
        if rec.p458 == 0 && rec.p45c == 0 { continue; }
        let texte = texte_affiche(rec);
        if texte.trim().is_empty() { continue; }
        let id = doc.next_id();
        doc.illustrations.push(Illustration::Texte {
            id, x: rec.p458 as f32, y: rec.p45c as f32, texte,
        });
    }
}
