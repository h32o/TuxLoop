//! Autres illustrations : rectangles, ellipses, crayons, images, prof, règles,
//! titres, contraintes d'intégrité et CIF (géométrie en phase 1, textes lus
//! dans les slots si blocks_ok). Extrait de parse.rs le 2026-12-27
//! (refactoring SOLID).

use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::super::assemble::{
    capture_rect_contrainte, capture_textes_contrainte, capture_titre, texte_affiche,
};
use super::ids::ModelIds;
use super::textes_attaches::capturer_textes_attaches;

pub(crate) fn assemble_illustrations(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    blocks_ok: bool,
    doc: &mut Document,
    ids: &mut ModelIds,
    warn: &mut Vec<String>,
) {
    // --- rectangles / ellipses / crayons (géométrie en phase 1) ---
    for rec in records.iter() {
        match rec.classe.as_str() {
            "CDrawRectangle" => {
                let id = doc.next_id();
                doc.illustrations.push(Illustration::Rectangle {
                    id,
                    x1: rec.rect[0] as f32, y1: rec.rect[1] as f32,
                    x2: rec.rect[2] as f32, y2: rec.rect[3] as f32,
                });
            }
            "CDrawEllipse" => {
                let id = doc.next_id();
                doc.illustrations.push(Illustration::Ellipse {
                    id,
                    x1: rec.rect[0] as f32, y1: rec.rect[1] as f32,
                    x2: rec.rect[2] as f32, y2: rec.rect[3] as f32,
                });
            }
            "CDrawCrayon" => {
                // points relatifs à l'origine (vérifié sous Wine)
                let o = rec.crayon_origine;
                let mut points: Vec<[f32; 2]> = rec.crayon_points.iter()
                    .map(|p| [(o[0] + p[0]) as f32, (o[1] + p[1]) as f32])
                    .collect();
                if points.is_empty() {
                    points.push([o[0] as f32, o[1] as f32]);
                }
                let textes_attaches = match capturer_textes_attaches(
                    records, par_id, std::slice::from_ref(&rec), blocks_ok,
                ) {
                    Ok(textes) => textes,
                    Err(erreur) => {
                        warn.push(format!(
                            "Crayon {} : {erreur} ; textes attachés non préservés", rec.id,
                        ));
                        Vec::new()
                    }
                };
                let id = doc.next_id();
                doc.illustrations.push(Illustration::Crayon { id, points, textes_attaches });
            }
            "CDrawImage" => {
                let id = doc.next_id();
                doc.illustrations.push(Illustration::Image {
                    id,
                    x1: rec.rect[0] as f32, y1: rec.rect[1] as f32,
                    x2: rec.rect[2] as f32, y2: rec.rect[3] as f32,
                    chemin: rec.image_chemin.clone(),
                });
            }
            "CDrawProf" => {
                let id = doc.next_id();
                doc.illustrations.push(Illustration::Prof {
                    id,
                    x1: rec.rect[0] as f32, y1: rec.rect[1] as f32,
                    x2: rec.rect[2] as f32, y2: rec.rect[3] as f32,
                    px: rec.prof_point[0] as f32, py: rec.prof_point[1] as f32,
                    style1: rec.prof_style1,
                });
            }
            "CDrawRegle" => {
                let id = doc.next_id();
                doc.illustrations.push(Illustration::Regle {
                    id,
                    x1: rec.rect[0] as f32, y1: rec.rect[1] as f32,
                    x2: rec.rect[2] as f32, y2: rec.rect[3] as f32,
                });
            }
            "CDrawTitre" => {
                let id = doc.next_id();
                let (texte, titre_loo) = capture_titre(records, par_id, rec, blocks_ok, id);
                let fond = TitreFondLoo::depuis_corps(&rec.corps_brut).unwrap_or_default();
                doc.illustrations.push(Illustration::Titre {
                    id,
                    x1: rec.rect[0] as f32, y1: rec.rect[1] as f32,
                    x2: rec.rect[2] as f32, y2: rec.rect[3] as f32,
                    texte,
                    style: rec.titre_style,
                    flags: rec.titre_flags,
                    fond,
                    titre_loo,
                });
            }
            "CDrawContrainte" => {
                let id = doc.next_id();
                ids.id_contrainte.insert(rec.id, id);
                // Nom, type, script SQL et commentaire sont lus avec leurs
                // formes originales ; le rayon reste dans style3[0], pas le type.
                let textes = capture_textes_contrainte(records, par_id, rec, blocks_ok);
                let rect_loo = capture_rect_contrainte(rec, id, &textes);
                doc.illustrations.push(Illustration::Contrainte {
                    id,
                    x: rec.rect[0] as f32, // position x (@+0x3d8)
                    y: rec.rect[1] as f32, // position y (@+0x3d8+4)
                    rayon: rec.style3[0],  // rayon du cercle (@+0x3e0)
                    type_contrainte: textes.type_contrainte,
                    nom: textes.nom,
                    commentaire: textes.commentaire,
                    script_sql: textes.script_sql,
                    textes_loo: textes.textes_loo,
                    arcs_loo: None, // rempli par assemble_contrainte_arcs
                    rect_loo,
                    liens: Vec::new(), // rempli plus bas via les CDrawArcContrainte
                });
            }
            "CDrawCif" => {
                // CIF (CDrawCif) — format REA 2026-12-27 : scratchpad/rea-cif-findings.md.
                // Corps 38 o : u16 + centre 2×i32 (@+0x390) + rayon (@+0x398) +
                // rect 4×i32 (@+0x39c) + 2 flags (@+0x3ac/+0x3b0).
                // Type dans champ 51 (m110) de l'élément genre 0 du slot 1 (block[1]).
                let id = doc.next_id();
                ids.id_cif.insert(rec.id, id);
                let mut type_cif = 0;
                let mut nom = String::new();
                let mut commentaire = String::new();
                if blocks_ok {
                    if rec.block[1] != 0 {
                        if let Some(&i) = par_id.get(&rec.block[1]) {
                            let t = &records[i];
                            if t.classe == "CDrawTexte" {
                                if let Some(el) = t.elements.first() {
                                    type_cif = el.m110;
                                }
                            }
                        }
                    }
                    if rec.block[0] != 0 {
                        if let Some(&i) = par_id.get(&rec.block[0]) {
                            let t = &records[i];
                            if t.classe == "CDrawTexte" {
                                nom = texte_affiche(t);
                            }
                        }
                    }
                    if rec.block[2] != 0 {
                        if let Some(&i) = par_id.get(&rec.block[2]) {
                            let t = &records[i];
                            if t.classe == "CDrawTexte" {
                                commentaire = texte_affiche(t);
                            }
                        }
                    }
                }
                doc.illustrations.push(Illustration::Cif {
                    id,
                    x: rec.rect[0] as f32, // centre x (@+0x390)
                    y: rec.rect[1] as f32, // centre y (@+0x394)
                    rayon: rec.style3[0],  // rayon (@+0x398)
                    type_cif,
                    nom,
                    commentaire,
                    liens: Vec::new(), // rempli via assemble_cif_liens
                });
            }
            _ => {}
        }
    }
}
