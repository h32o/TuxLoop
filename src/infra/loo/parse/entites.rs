//! Assemblage des entités et associations dans l'ordre des records, avec
//! l'attachement de leurs textes (nom, porteur de rubriques, vide).
//! Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::super::assemble::{attache_textes, capture_slot2_csl1_vide, capture_textes_objet, Cible};
use super::ids::ModelIds;

pub(crate) fn assemble_entites_relations(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    doc: &mut Document,
    ids: &mut ModelIds,
) {
    // --- entités et associations, avec leurs textes attachés (slots 1-3) ---
    for rec in records.iter() {
        if rec.classe == "CDrawEntite" || rec.classe == "CDrawEntiteUML" {
            let (l, t, rr, bb) = (rec.rect[0], rec.rect[1], rec.rect[2], rec.rect[3]);
            let id = doc.next_id();
            doc.entites.push(Entite {
                id, nom: String::new(),
                commentaire: String::new(),
                x: l as f32, y: t as f32,
                largeur: (rr - l) as f32,
                hauteur_stockee: Some(bb - t),
                uml_loo: None,
                slot2_csl1_loo: if rec.classe == "CDrawEntite" {
                    capture_slot2_csl1_vide(records, par_id, rec)
                } else {
                    None
                },
                textes_loo: None,
                rubriques: Vec::new(),
            });
            ids.id_entite.insert(rec.id, id);
            let ie = doc.entites.len() - 1;
            attache_textes(records, par_id, rec, doc, Cible::Entite(ie));
            if rec.classe == "CDrawEntite" {
                let (commentaire, textes_loo) = capture_textes_objet(
                    records, par_id, rec, &doc.entites[ie].nom,
                );
                doc.entites[ie].commentaire = commentaire;
                doc.entites[ie].textes_loo = textes_loo;
            }
        } else if rec.classe == "CDrawRelation" {
            let v = &rec.relation_vals;
            let id = doc.next_id();
            // REA 2026-12-27 : le fichier stocke le CENTRE (v[0],v[1]) et les
            // DEMI-extents (v[2]=demi-largeur, v[3]=demi-hauteur) — prouvé par
            // scratchpad/rea-render-relation-findings.md et vérifié sur
            // Exercice-entreprise.loo (centre (980,530) equidistant des 3 entités).
            // Le modèle utilise coin haut-gauche + taille pleine : conversion ici.
            let demi_l = v[2] as f32;
            let demi_h = v[3] as f32;
            doc.associations.push(Association {
                id, nom: String::new(),
                commentaire: String::new(),
                x: v[0] as f32 - demi_l,
                y: v[1] as f32 - demi_h,
                largeur: (2.0 * demi_l).max(2.0),
                hauteur: (2.0 * demi_h).max(2.0),
                rubriques: Vec::new(),
                // REA 2026-12-27 : relation_vals[7] = marge (mem +0x39c),
                // relation_vals[6] = flag rendu (mem +0x3ac).
                // scratchpad/rea-formalism-modes-findings.md §5-6.
                marge: v[7],
                flag_rendu: v[6],
                slot2_csl1_loo: capture_slot2_csl1_vide(records, par_id, rec),
                textes_loo: None,
            });
            ids.id_relation.insert(rec.id, id);
            let ia = doc.associations.len() - 1;
            attache_textes(records, par_id, rec, doc, Cible::Association(ia));
            let (commentaire, textes_loo) = capture_textes_objet(
                records, par_id, rec, &doc.associations[ia].nom,
            );
            doc.associations[ia].commentaire = commentaire;
            doc.associations[ia].textes_loo = textes_loo;
        }
    }

    // Seconde passe : toutes les relations sont maintenant indexées, y compris
    // celles qui suivent une boîte UML dans le fichier.
    for rec in records.iter().filter(|r| r.classe == "CDrawEntiteUML") {
        let Some(&id_entite) = ids.id_entite.get(&rec.id) else { continue };
        let parent = ids.id_relation.get(&rec.block[5]).copied();
        let troisieme_csl1 = if rec.block[2] == 0 {
            Vec::new()
        } else {
            par_id.get(&rec.block[2])
                .map(|&i| records[i].csl1.clone())
                .unwrap_or_default()
        };
        if let Some(e) = doc.entite_mut(id_entite) {
            e.uml_loo = Some(UmlLoo {
                parent,
                flags: rec.entite_flags,
                troisieme_csl1,
            });
        }
    }
}
