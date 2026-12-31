//! Passe « entités » : records CDrawEntite et leurs trois textes
//! (nom, porteur de rubriques, texte vide).
//! Extrait de serialize.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use super::super::plan::{W, Plan};
use super::super::templates::*;
use super::textes_objets::{csl1_commentaire, plan_nom};

pub(crate) fn plan_entites(entites: &[Entite], plan: &mut Plan) {
    for e in entites {
        let id_e = plan.new_id();
        let id_nom = plan.new_id();
        let id_porteur = plan.new_id();
        let id_vide = plan.new_id();
        plan.id_entite.push((e.id, id_e));
        // Hauteur lue dans le rectangle original, ou repli pour une entité nouvelle.
        let h = e.hauteur_externe();
        let mut w = W::new();
        w.u16(e.uml_loo.as_ref().map(|u| u.flags).unwrap_or(0));
        w.i32(e.x as i32);
        w.i32(e.y as i32);
        w.i32(e.x as i32 + e.largeur as i32);
        w.i32(e.y as i32 + h);
        let (classe, base) = if e.uml_loo.is_some() {
            ("CDrawEntiteUML", BASE_ENTITE_UML)
        } else {
            ("CDrawEntite", BASE_ENTITE)
        };
        plan.push(classe, base, id_e, &w.b,
            [id_nom, id_porteur, id_vide, 0, 0, 0]);
        if let Some(parent) = e.uml_loo.as_ref().and_then(|u| u.parent) {
            let index = plan.records.len() - 1;
            plan.uml_parents.push((index, parent));
        }
        // texte nom : forme originale tant que le nom logique est inchangé
        plan_nom(plan, id_nom, id_e, &e.nom, e.textes_loo.as_ref());
        // texte porteur de rubriques
        let mut elems = Vec::new();
        for r in &e.rubriques {
            elems.extend_from_slice(&Plan::element_rubrique(r));
        }
        plan.push_texte(id_porteur, &[String::new()], &elems,
            e.rubriques.len() as i32, 1, 0, 0, id_e);
        // Texte slot 2 : les boîtes UML et les entités originales distinguent [] de [""].
        let forme_vide = e.uml_loo.as_ref()
            .map(|u| u.troisieme_csl1.as_slice())
            .or_else(|| e.slot2_csl1_loo.as_deref())
            .unwrap_or(&[]);
        let troisieme = csl1_commentaire(&e.commentaire, e.textes_loo.as_ref(), forme_vide);
        plan.push_texte(id_vide, &troisieme, &[], 0, 2, 0, 0, id_e);
    }
}

/// Résout le slot parent des boîtes UML après l'assignation des ids de relations.
pub(crate) fn patch_parents_uml(plan: &mut Plan) {
    let relations = plan.id_relation.clone();
    for (index, parent) in std::mem::take(&mut plan.uml_parents) {
        let relation = relations.iter().find(|pair| pair.0 == parent).map(|pair| pair.1);
        if let Some(id_relation) = relation {
            if let Some(rec) = plan.records.get_mut(index) {
                rec.block[5] = id_relation;
            }
        } else {
            plan.avertissements.push(format!("boîte UML : relation parente {parent} absente"));
        }
    }
}
