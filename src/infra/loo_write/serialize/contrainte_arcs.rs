//! Réémission validée des paires CDrawArcContrainte originales.
//! Les charges brutes sont mappées dans l'ordre d'ids historique du port afin
//! de préserver orientation et payloads sans réordonner les records.

use crate::domain::model::*;
use super::super::plan::Plan;
use super::cibles::{loo_entite, loo_relation};
use std::collections::{BTreeMap, BTreeSet};

struct ChaineValidee<'a> {
    arc_cible: &'a ContrainteArcRecordLoo,
    arc_contrainte: &'a ContrainteArcRecordLoo,
    par_id: BTreeMap<i32, &'a ContrainteArcRecordLoo>,
}

fn refus(contrainte_id: u32, plan: &mut Plan, raison: &str) -> bool {
    plan.avertissements.push(format!(
        "contrainte {contrainte_id} : arcs bruts non préservés ({raison}), régénération sémantique"
    ));
    false
}

fn jumeau(rec: &ContrainteArcRecordLoo) -> i32 {
    if rec.block[3] != 0 { rec.block[3] } else { rec.block[4] }
}

fn valider_chaine(chain: &ContrainteArcLienLoo) -> Result<ChaineValidee<'_>, &'static str> {
    if chain.records.len() != 8 {
        return Err("paire incomplète");
    }
    let par_id: BTreeMap<i32, &ContrainteArcRecordLoo> = chain.records.iter()
        .map(|r| (r.id, r))
        .collect();
    if par_id.len() != 8 || par_id.contains_key(&0) {
        return Err("ids dupliqués ou nuls");
    }

    for rec in &chain.records {
        if rec.corps.len() < 104
            || !matches!(rec.classe.as_str(), "CDrawArcContrainte" | "CDrawTexte")
        {
            return Err("classe ou corps invalide");
        }
        if (0..5).any(|k| rec.block[k] != 0 && !par_id.contains_key(&rec.block[k])) {
            return Err("référence de slot externe");
        }
        match rec.classe.as_str() {
            "CDrawArcContrainte" => {
                if !matches!(rec.proprietaire,
                    ContrainteArcProprietaireLoo::Contrainte | ContrainteArcProprietaireLoo::Cible)
                {
                    return Err("propriétaire d'arc invalide");
                }
            }
            "CDrawTexte" => {
                if !matches!(rec.proprietaire, ContrainteArcProprietaireLoo::Segment(_))
                    || rec.block[..5] != [0; 5]
                {
                    return Err("propriétaire de texte invalide");
                }
            }
            _ => unreachable!(),
        }
    }

    let arc_cible = chain.records.iter().filter(|r| {
        r.classe == "CDrawArcContrainte"
            && r.proprietaire == ContrainteArcProprietaireLoo::Cible
    }).collect::<Vec<_>>();
    let arc_contrainte = chain.records.iter().filter(|r| {
        r.classe == "CDrawArcContrainte"
            && r.proprietaire == ContrainteArcProprietaireLoo::Contrainte
    }).collect::<Vec<_>>();
    if arc_cible.len() != 1 || arc_contrainte.len() != 1 {
        return Err("propriétaires de paire ambiguës");
    }
    let arc_cible = arc_cible[0];
    let arc_contrainte = arc_contrainte[0];
    if jumeau(arc_cible) != arc_contrainte.id || jumeau(arc_contrainte) != arc_cible.id {
        return Err("jumeaux non réciproques");
    }
    let tetes = [arc_cible, arc_contrainte].iter()
        .filter(|a| a.block[3] == 0 && a.block[4] != 0).count();
    let queues = [arc_cible, arc_contrainte].iter()
        .filter(|a| a.block[3] != 0 && a.block[4] == 0).count();
    if tetes != 1 || queues != 1 {
        return Err("orientation tête/queue invalide");
    }

    for arc in [arc_cible, arc_contrainte] {
        let extra = arc.arc_extra.ok_or("CRattach d'arc absent")?;
        let drapeau = u16::from_le_bytes([extra[0], extra[1]]);
        if drapeau == 0 {
            let point = arc.arc_point.ok_or("point de cassure absent")?;
            let x = i32::from_le_bytes(extra[2..6].try_into().unwrap());
            let y = i32::from_le_bytes(extra[6..10].try_into().unwrap());
            if x != point[0] || y != point[1] {
                return Err("coordonnées CRattach incohérentes");
            }
        } else if arc.arc_point.is_some() {
            return Err("point de cassure sans drapeau zéro");
        }
        for slot in 0..3 {
            let tid = arc.block[slot];
            if tid == 0 { return Err("texte de slot absent"); }
            let texte = par_id.get(&tid).ok_or("texte de slot absent")?;
            if texte.classe != "CDrawTexte"
                || texte.proprietaire != ContrainteArcProprietaireLoo::Segment(arc.id)
                || texte.block != [0, 0, 0, 0, 0, arc.id]
            {
                return Err("backlink de texte incohérent");
            }
        }
    }

    Ok(ChaineValidee { arc_cible, arc_contrainte, par_id })
}

fn cibles_courantes(
    liens: &[u32],
    plan: &Plan,
) -> Option<Vec<(ContrainteCibleLoo, i32)>> {
    liens.iter().map(|&id| {
        if let Some(loo) = loo_entite(id, plan) {
            Some((ContrainteCibleLoo { id, genre: ContrainteCibleGenreLoo::Entite }, loo))
        } else if let Some(loo) = loo_relation(id, plan) {
            Some((ContrainteCibleLoo { id, genre: ContrainteCibleGenreLoo::Association }, loo))
        } else {
            None
        }
    }).collect()
}

/// Rejoue toutes les paires si leur instantané est frais. Retourne false sans
/// assigner aucun id d'arc si le repli sémantique est requis.
pub(crate) fn plan_arcs_contrainte_bruts(
    contrainte_id: u32,
    id_c: i32,
    liens: &[u32],
    arcs: Option<&ContrainteArcsLoo>,
    plan: &mut Plan,
) -> bool {
    let Some(arcs) = arcs else { return false };
    let Some(courantes) = cibles_courantes(liens, plan) else {
        return refus(contrainte_id, plan, "cible introuvable");
    };
    let cibles: Vec<ContrainteCibleLoo> = courantes.iter().map(|(c, _)| *c).collect();
    if arcs.version != 51 {
        return refus(contrainte_id, plan, "layout non v51");
    }
    if arcs.semantics.contrainte_id != contrainte_id || arcs.semantics.cibles != cibles {
        return refus(contrainte_id, plan, "sémantique modifiée");
    }
    if arcs.liens.len() != courantes.len()
        || arcs.liens.iter().zip(&courantes).any(|(chain, (cible, _))| chain.cible != *cible)
    {
        return refus(contrainte_id, plan, "ordre des cibles modifié");
    }

    let nombre = arcs.liens.iter().map(|c| c.records.len()).sum::<usize>();
    let anciens: BTreeSet<i32> = arcs.liens.iter()
        .flat_map(|c| c.records.iter().map(|r| r.id))
        .collect();
    if anciens.len() != nombre || anciens.contains(&0) {
        return refus(contrainte_id, plan, "ids dupliqués ou nuls");
    }
    let valides = match arcs.liens.iter().map(valider_chaine).collect::<Result<Vec<_>, _>>() {
        Ok(valides) => valides,
        Err(raison) => return refus(contrainte_id, plan, raison),
    };

    for (valide, (_, id_cible)) in valides.iter().zip(&courantes) {
        let arc_cible = valide.arc_cible;
        let arc_contrainte = valide.arc_contrainte;
        let id_arc_cible = plan.new_id();
        let id_arc_ct = plan.new_id();
        let id_t1 = plan.new_id();
        let id_t2 = plan.new_id();
        let id_t3 = plan.new_id();
        let id_t4 = plan.new_id();
        let id_t5 = plan.new_id();
        let id_t6 = plan.new_id();
        let ids_textes = [id_t1, id_t2, id_t3, id_t4, id_t5, id_t6];

        let mut nouveaux = BTreeMap::new();
        nouveaux.insert(arc_cible.id, id_arc_cible);
        nouveaux.insert(arc_contrainte.id, id_arc_ct);
        for (arc, depart) in [(arc_cible, 0usize), (arc_contrainte, 3usize)] {
            for slot in 0..3 {
                nouveaux.insert(arc.block[slot], ids_textes[depart + slot]);
            }
        }

        for (arc, nouveau_id, proprietaire) in [
            (arc_cible, id_arc_cible, *id_cible),
            (arc_contrainte, id_arc_ct, id_c),
        ] {
            let mut block = arc.block;
            for k in 0..5 {
                if block[k] != 0 { block[k] = nouveaux[&block[k]]; }
            }
            block[5] = proprietaire;
            let emis = plan.push_brut(
                "CDrawArcContrainte", arc.corps.clone(), nouveau_id, block,
                None, arc.arc_point, arc.arc_extra,
            );
            assert!(emis, "corps brut validé avant émission");
        }
        for (arc, parent, depart) in [
            (arc_cible, id_arc_cible, 0usize),
            (arc_contrainte, id_arc_ct, 3usize),
        ] {
            for slot in 0..3 {
                let ancien_id = arc.block[slot];
                let texte = valide.par_id[&ancien_id];
                let nouveau_id = ids_textes[depart + slot];
                let emis = plan.push_brut(
                    "CDrawTexte", texte.corps.clone(), nouveau_id,
                    [0, 0, 0, 0, 0, parent], None, None, None,
                );
                assert!(emis, "texte brut validé avant émission");
            }
        }

    }
    true
}
