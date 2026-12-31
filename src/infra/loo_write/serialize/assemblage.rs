//! Assemblage du fichier .loo : en-tête, blob de réglages patché, script LDD,
//! collection des records (index de classes) et blocs de liaison.
//! Extrait de serialize.rs le 2026-12-27 (refactoring SOLID).
//! N'alloue aucun id : consomme le plan dans l'ordre où les passes l'ont rempli.

use crate::domain::model::*;
use crate::infra::loo::est_arc;
use super::super::plan::{W, Plan};
use super::super::templates::*;

/// Rejoue les paramètres originaux seulement s'ils décrivent toujours le
/// script et le SGBD courants. Sinon, conserve le comportement historique
/// (liste vide et 89 paramètres vides) en signalant explicitement la perte.
fn ecrire_parametres(w: &mut W, doc: &Document, warn: &mut Vec<String>) {
    if let Some(params) = &doc.parametres_loo {
        let frais = params.script_source == doc.script && params.sgbd_source == doc.sgbd;
        if frais && params.valeurs.len() == NB_PARAMS {
            w.csl(&params.liste);
            for valeur in &params.valeurs {
                w.bom(valeur);
            }
            return;
        }
        if frais {
            warn.push(format!(
                "paramètres d'en-tête non rejoués : {} valeurs au lieu de {NB_PARAMS}",
                params.valeurs.len()
            ));
        } else {
            warn.push(
                "paramètres d'en-tête originaux non rejoués : script ou SGBD cible modifié".into()
            );
        }
    }
    w.write_count(0);
    for _ in 0..NB_PARAMS {
        w.bom("");
    }
}

fn patch_mode_sgbd(blob: &mut [u8], doc: &Document, warn: &mut Vec<String>) {
    let mode_dans_blob = i32::from_le_bytes([
        blob[0x1c0], blob[0x1c1], blob[0x1c2], blob[0x1c3],
    ]);
    let mode_source = doc.mode_sgbd_brut().unwrap_or(mode_dans_blob);
    let source_nomme = SgbD::depuis_mode(mode_source);
    if source_nomme.is_none() {
        warn.push(format!(
            "mode SGBD original inconnu ({mode_source}) : valeur brute conservée sauf choix nommé explicite"
        ));
    }
    match doc.sgbd.mode_original() {
        None => {
            // Générique est un choix synthétique du port, pas Access 0.
            blob[0x1c0..0x1c4].copy_from_slice(&mode_source.to_le_bytes());
            warn.push(format!(
                "SGBD « Générique » sans mode original équivalent : mode brut {mode_source} conservé avec avertissement"
            ));
        }
        Some(mode_cible) => {
            if source_nomme == Some(doc.sgbd) {
                // Préserve notamment les valeurs 9..19 qui sont un repli
                // Access dans l'original, plutôt que de les canoniser en 0.
                blob[0x1c0..0x1c4].copy_from_slice(&mode_source.to_le_bytes());
            } else {
                blob[0x1c0..0x1c4].copy_from_slice(&mode_cible.to_le_bytes());
            }
        }
    }
}

fn avertir_metadata_custom(doc: &Document, warn: &mut Vec<String>) {
    if doc.sgbd != SgbD::Custom {
        return;
    }
    let invalides = doc
        .entites
        .iter()
        .filter(|e| e.uml_loo.is_none())
        .flat_map(|e| e.rubriques.iter())
        .chain(doc.associations.iter().flat_map(|a| a.rubriques.iter()))
        .filter(|r| !r.sql_loo_est_frais())
        .count();
    if invalides > 0 {
        warn.push(format!(
            "SGBD personnalisé : {invalides} rubrique(s) sans métadonnées SQL v51 fraîches ; export LDD bloqué"
        ));
    }
}

pub(crate) fn assemble_file(doc: &Document, mut plan: Plan) -> (Vec<u8>, Vec<String>) {
    let mut w = W::new();
    // en-tête
    w.i32(10000);
    w.i32(10000);
    w.i32(0x00F0F0F0);
    w.i32(doc.grille as i32);
    w.u16(0);
    w.u16(1);
    w.i32(0x0080C0C0);
    // Blob : on part du blob ORIGINAL s'il existe (préserve tous les réglages
    // non gérés par le port — notation m_a20, couleurs héritage m_7b0, m_7c8,
    // ombres, polices… ; bug de perte confirmé par scratchpad/blob_roundtrip_check.py),
    // sinon du gabarit par défaut. Seuls les champs gérés sont patchés.
    // REA 2026-12-27.
    let mut blob: Vec<u8> = match &doc.blob_orig {
        Some(b) if b.len() == 2188 => b.clone(),
        _ => BLOB.to_vec(),
    };
    // Version : l'écrivain émet toujours des records v51 → le blob doit déclarer 51.
    blob[0..4].copy_from_slice(&51i32.to_le_bytes());
    patch_mode_sgbd(&mut blob, doc, &mut plan.avertissements);
    avertir_metadata_custom(doc, &mut plan.avertissements);
    let patch_couleur = |blob: &mut Vec<u8>, off: usize, rgb: [u8; 3]| {
        let colorref: i32 = (rgb[0] as i32) | ((rgb[1] as i32) << 8) | ((rgb[2] as i32) << 16);
        blob[off..off+4].copy_from_slice(&colorref.to_le_bytes());
    };
    patch_couleur(&mut blob, 0x24, doc.couleurs.fond_feuille);
    patch_couleur(&mut blob, 0x28, doc.couleurs.fond_entite);
    patch_couleur(&mut blob, 0x2C, doc.couleurs.fond_assoc);
    patch_couleur(&mut blob, 0x698, doc.couleurs.fond_entete);
    // Modes de formalisme (REA 2026-12-27 : scratchpad/rea-formalism-modes-findings.md §2-3)
    // blob+0x454 = m_7c0 = MCD mode (0=Standard, 1=Flèche, 2=Asso simplifiée)
    // blob+0x714 = m_a80 = UML mode (0=Standard, 1=Simplifié)
    // blob+0x6B4 = m_a20 = notation (0=Flèche DF, 1=Crow's foot)
    blob[0x454..0x458].copy_from_slice(&doc.mode_mcd.to_le_bytes());
    blob[0x714..0x718].copy_from_slice(&doc.mode_uml.to_le_bytes());
    blob[0x6B4..0x6B8].copy_from_slice(&doc.notation.to_le_bytes());
    // m_a14 : hauteur des CDrawEntiteUML, normalisée à la lecture par l'original.
    blob[0x6A8..0x6AC].copy_from_slice(&doc.hauteur_entete_uml.to_le_bytes());
    w.raw(&blob);
    for zoom in doc.zooms_orig.unwrap_or([200, 200, 100, 100]) {
        w.i32(zoom);
    }
    w.u16(0);
    // Script LDD embarqué (doc+0x348) : l'archive original l'écrit tel quel,
    // y compris vide ; la génération alimente les volets, pas ce champ au save.
    w.bom(&doc.script);
    ecrire_parametres(&mut w, doc, &mut plan.avertissements);
    // collection
    w.write_count(plan.records.len());
    // counter en u32 : évite le débordement sur les gros fichiers.
    // L'index de classe doit tenir dans 15 bits (tag 0x8000|idx) — en pratique
    // les classes sont définies tôt et leurs index restent bas.
    let mut classes: Vec<(&'static str, u16)> = Vec::new();
    let mut counter: u32 = 1;
    for rec in &plan.records {
        match classes.iter().find(|(n, _)| *n == rec.classe) {
            Some((_, idx)) => {
                w.u16(0x8000 | idx);
            }
            None => {
                if counter > 0x7FFF {
                    plan.avertissements.push(format!(
                        "compteur de classe dépassé (>{:#x}) : classe {} non référençable",
                        0x7FFF, rec.classe));
                    counter += 1;
                    continue;
                }
                let idx = counter as u16;
                counter += 1;
                classes.push((rec.classe, idx));
                w.u16(0xFFFF);
                w.u16(0); // schéma
                w.u16(rec.classe.len() as u16);
                w.raw(rec.classe.as_bytes());
            }
        }
        counter += 1; // l'objet consomme un numéro du compteur partagé
        w.raw(&rec.corps);
    }
    // blocs de liaison (phase 2), dans l'ordre des records
    for rec in &plan.records {
        for v in rec.block {
            w.i32(v);
        }
        if est_arc(rec.classe) {
            // CRattach des arcs (14 o) : u16 drapeau + x + y + i32 0.
            // Le brut des chaînes originales est prioritaire (sentinelles UML) ;
            // les arcs sémantiques conservent la génération existante.
            if let Some(extra) = rec.arc_extra {
                w.raw(&extra);
            } else if let Some([x, y]) = rec.arc_point {
                w.u16(0);
                w.i32(x);
                w.i32(y);
                w.i32(0);
            } else {
                w.u16(1);
                w.raw(&[0u8; 12]);
            }
        } else if let Some([x, y]) = rec.sommet {
            // extra CRattach d'un sommet CDrawTrait/CDrawFleche (14 o) :
            // u16 drapeau 0 + sommet (x, y) + i32 0 — forme observée dans illus.loo
            w.u16(0);
            w.i32(x);
            w.i32(y);
            w.i32(0);
        }
    }

    (w.b, plan.avertissements)
}
