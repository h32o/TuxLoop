//! Passe « liens » : paires ou chaînes d'arcs CDrawArc entre entité et
//! association, étiquettes de cardinalité et éléments de rôle.
//! Extrait de serialize.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use super::super::plan::{W, Plan, code_cardinalite};
use super::super::templates::*;
use super::cibles::{loo_entite, loo_relation};
use super::regular_chain::plan_lien_brut;
use std::collections::BTreeSet;

fn numero_etiquette(etiquette: &str) -> Option<usize> {
    let suffixe = etiquette.strip_prefix("Lien ")?;
    if suffixe.is_empty() || !suffixe.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffixe.parse::<usize>().ok().filter(|&n| n > 0)
}

fn etiquette_conservee(lien: &Lien) -> Option<&str> {
    if let Some(layout) = lien.layout_loo.as_ref() {
        return match &layout.etiquette {
            RegularLinkLabelLoo::Texte(texte) => Some(texte),
            _ => None,
        };
    }
    let chain = lien.chain_loo.as_ref()?;
    match &chain.semantics.layout.etiquette {
        RegularLinkLabelLoo::Texte(texte) => Some(texte),
        _ => None,
    }
}

pub(crate) fn plan_liens(liens: &[Lien], plan: &mut Plan) {
    let mut numeros_utilises: BTreeSet<usize> = liens.iter()
        .filter_map(etiquette_conservee)
        .filter_map(numero_etiquette)
        .collect();
    for (k, l) in liens.iter().enumerate() {
        if plan_lien_brut(l, plan) { continue; }
        let (Some(id_e), Some(id_a)) = (loo_entite(l.entite_id, plan), loo_relation(l.association_id, plan)) else {
            plan.avertissements.push(format!("lien {} : extrémité introuvable, ignoré", l.id));
            continue;
        };
        let layout = l.layout_loo.clone().unwrap_or_default();
        let (proprio_arc1, proprio_arc2) = match layout.head_owner {
            RegularLinkHeadOwnerLoo::Entite => (id_e, id_a),
            RegularLinkHeadOwnerLoo::Association => (id_a, id_e),
        };
        // Le modèle est canonique entité → association ; le fichier suit la tête.
        let points: Vec<[f32; 2]> = match layout.head_owner {
            RegularLinkHeadOwnerLoo::Entite => l.points.clone(),
            RegularLinkHeadOwnerLoo::Association => l.points.iter().rev().copied().collect(),
        };
        let id_arc1 = plan.new_id(); // arc de tête porteur des cardinalités
        let id_arc2 = plan.new_id(); // arc terminal
        let id_lien = match &layout.etiquette {
            RegularLinkLabelLoo::Absent => 0,
            _ => plan.new_id(),
        };
        let id_c1 = plan.new_id();   // cardinalité côté entité (avec élément)
        let id_c2 = plan.new_id();   // cardinalité côté association (sans élément)
        let id_q1 = plan.new_id();   // étiquettes « ??? » / vides de l'arc 2
        let id_q2 = plan.new_id();
        let id_q3 = plan.new_id();
        // corps d'arc : 3×i32 nuls + étiquette vide
        let mut w = W::new();
        w.i32(0); w.i32(0); w.i32(0);
        w.bom("");
        let corps_arc = w.b.clone();

        if points.is_empty() {
            // Lien simple : paire d'arcs jumeaux (forme historique).
            plan.push("CDrawArc", BASE_ARC, id_arc1, &corps_arc,
                [id_lien, id_c1, id_c2, 0, id_arc2, proprio_arc1]);
            plan.push("CDrawArc", BASE_ARC, id_arc2, &corps_arc,
                [id_q1, id_q2, id_q3, id_arc1, 0, proprio_arc2]);
        } else {
            // Lien avec cassures : chaîne d'arcs tête → cassures → terminal.
            // Vérifié sur cassure_work.loo (1 cassure) et cassure_example.loo (chaîne de 2).
            let n = points.len();
            let mut cassure_ids: Vec<i32> = Vec::with_capacity(n);
            for _ in 0..n {
                cassure_ids.push(plan.new_id());
            }
            let first_next = if n > 0 { cassure_ids[0] } else { id_arc2 };
            plan.push("CDrawArc", BASE_ARC, id_arc1, &corps_arc,
                [id_lien, id_c1, id_c2, 0, first_next, proprio_arc1]);
            // Arcs de cassure : block[3]=précédent, block[4]=suivant, block[5]=0.
            for i in 0..n {
                let prev = if i == 0 { id_arc1 } else { cassure_ids[i - 1] };
                let next = if i + 1 < n { cassure_ids[i + 1] } else { id_arc2 };
                let idx = plan.records.len();
                plan.push("CDrawArc", BASE_ARC, cassure_ids[i], &corps_arc,
                    [0, 0, 0, prev, next, 0]);
                plan.records[idx].arc_point = Some([
                    points[i][0] as i32,
                    points[i][1] as i32,
                ]);
            }
            let last_prev = if n > 0 { cassure_ids[n - 1] } else { id_arc1 };
            plan.push("CDrawArc", BASE_ARC, id_arc2, &corps_arc,
                [id_q1, id_q2, id_q3, last_prev, 0, proprio_arc2]);
        }
        // étiquettes de l'arc 2 (dans l'ordre des slots) — toutes vides,
        // le rôle est stocké dans les éléments du texte u4dc=1 de l'arc 1
        // (format de l'original, REA 2026-12-27).
        plan.push_texte(id_q1, &["???".into()], &[], 0, 0, 0, 0, id_arc2);
        plan.push_texte(id_q2, &[String::new()], &[], 0, 1, 0, 0, id_arc2);
        plan.push_texte(id_q3, &[String::new()], &[], 0, 2, 0, 0, id_arc2);
        match &layout.etiquette {
            RegularLinkLabelLoo::Absent => {}
            RegularLinkLabelLoo::Texte(texte) => {
                plan.push_texte(id_lien, &[texte.clone()], &[], 0, 0, 0, 0, id_arc1);
            }
            RegularLinkLabelLoo::Auto => {
                let mut numero = k + 1;
                while numeros_utilises.contains(&numero) { numero += 1; }
                numeros_utilises.insert(numero);
                plan.push_texte(id_lien, &[format!("Lien {}", numero)], &[], 0, 0, 0, 0, id_arc1);
            }
        }

        // Texte u4dc=1 de l'arc de tête : contient les éléments genre 1
        // (cardinalité) et genre 2 (rôle, optionnel) — format de l'original.
        let code_ent = if l.card_min.is_some() || l.card_max.is_some() {
            4 // code « personnalisé » : Min/Max en champs 41/42
        } else {
            code_cardinalite(l.card_entite)
        };
        let elem_card = Plan::element_carte_full(
            code_ent,
            l.identifiant_relatif,
            l.card_min,
            l.card_max,
            l.lissage,
        );
        if !l.role_libelle.is_empty() {
            // Deux éléments : genre 1 (cardinalité) + genre 2 (rôle).
            let elem_role = Plan::element_role(
                &l.role_libelle,
                l.role_afficher,
                l.suffixer_cles,
                l.renommer_cle,
            );
            let mut elements = elem_card;
            elements.extend_from_slice(&elem_role);
            plan.push_texte(id_c1, &["2".into()], &elements, 2, 1, 0, 0, id_arc1);
        } else {
            plan.push_texte(id_c1, &["2".into()], &elem_card, 1, 1, 0, 0, id_arc1);
        }
        if l.card_asso != Cardinalite::ZeroN {
            plan.avertissements.push(format!(
                "lien {} : cardinalité côté association {} non preservée (forme 0,n écrite)",
                l.id, l.card_asso.affiche()));
        }
        plan.push_texte(id_c2, &["2".into()], &[], 0, 2, 0, 0, id_arc1);
    }
}
