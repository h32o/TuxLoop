//! Passe « associations » : records CDrawRelation et leurs trois textes.
//! Extrait de serialize.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use super::super::plan::{W, Plan};
use super::super::templates::*;
use super::textes_objets::{csl1_commentaire, plan_nom};

pub(crate) fn plan_associations(associations: &[Association], plan: &mut Plan) {
    for a in associations {
        let id_a = plan.new_id();
        let id_nom = plan.new_id();
        let id_milieu = plan.new_id();
        let id_vide = plan.new_id();
        plan.id_relation.push((a.id, id_a));
        let mut w = W::new();
        // REA 2026-12-27 : le fichier stocke le CENTRE + DEMI-extents alors que
        // le modèle utilise coin haut-gauche + taille pleine → reconversion.
        // (scratchpad/rea-render-relation-findings.md)
        let cx = (a.x + a.largeur / 2.0).round() as i32;
        let cy = (a.y + a.hauteur / 2.0).round() as i32;
        let demi_l = (a.largeur / 2.0).round() as i32;
        let demi_h = (a.hauteur / 2.0).round() as i32;
        w.i32(cx);              // v[0] = centre x (mem +0x390)
        w.i32(cy);              // v[1] = centre y (mem +0x394)
        w.i32(demi_l);          // v[2] = demi-largeur (mem +0x398)
        w.i32(demi_h);          // v[3] = demi-hauteur (mem +0x3a0)
        w.i32(-50);
        w.i32(50);
        w.i32(a.flag_rendu);     // v[6] = flag rendu (mem +0x3ac)
        w.i32(a.marge);          // v[7] = marge (mem +0x39c) — REA 2026-12-27
        w.i32(0);
        w.i32(0);
        w.bom("");   // chaîne vide constante
        plan.push("CDrawRelation", BASE_RELATION, id_a, &w.b,
            [id_nom, id_milieu, id_vide, 0, 0, 0]);
        plan_nom(plan, id_nom, id_a, &a.nom, a.textes_loo.as_ref());
        // porteur de rubriques d'association (vide observé, éléments si présentes)
        let mut elems = Vec::new();
        for r in &a.rubriques {
            elems.extend_from_slice(&Plan::element_rubrique(r));
        }
        plan.push_texte(id_milieu, &[String::new()], &elems,
            a.rubriques.len() as i32, 1, 0, 0, id_a);
        let forme_vide = a.slot2_csl1_loo.as_deref().unwrap_or(&[]);
        let troisieme = csl1_commentaire(&a.commentaire, a.textes_loo.as_ref(), forme_vide);
        plan.push_texte(id_vide, &troisieme, &[], 0, 2, 0, 0, id_a);
    }
}
