//! Réémission d'une chaîne CDrawArc régulière originale.
//! Responsabilité : valider toute la chaîne et sa fraîcheur sémantique avant
//! d'assigner les ids, puis remapper les liens sans modifier les autres octets.

use crate::domain::model::*;
use super::super::plan::Plan;
use std::collections::{BTreeMap, BTreeSet};

fn classe_statique(classe: &str) -> Option<&'static str> {
    match classe {
        "CDrawArc" => Some("CDrawArc"),
        "CDrawTexte" => Some("CDrawTexte"),
        _ => None,
    }
}

fn refus(lien: &Lien, plan: &mut Plan, raison: &str) -> bool {
    plan.avertissements.push(format!(
        "lien {} : chaîne brute non préservée ({raison}), régénération sémantique",
        lien.id
    ));
    false
}

fn valider(chain: &RegularLinkLoo, plan: &Plan) -> Result<(), &'static str> {
    if chain.version != 51 || chain.records.is_empty() {
        return Err("layout v51 incomplet");
    }
    let anciens: BTreeSet<i32> = chain.records.iter().map(|r| r.id).collect();
    if anciens.len() != chain.records.len() || anciens.contains(&0) {
        return Err("ids dupliqués ou nuls");
    }
    let par_id: BTreeMap<i32, &RegularRecordLoo> = chain.records.iter()
        .map(|rec| (rec.id, rec))
        .collect();
    for rec in &chain.records {
        if classe_statique(&rec.classe).is_none() || rec.corps.len() < 104 {
            return Err("classe ou corps invalide");
        }
        if (0..5).any(|k| rec.block[k] != 0 && !anciens.contains(&rec.block[k])) {
            return Err("référence de slot externe");
        }
        match rec.proprietaire {
            RegularLinkOwnerLoo::Entite(eid)
                if plan.id_entite.iter().any(|(m, _)| *m == eid) => {}
            RegularLinkOwnerLoo::Association(aid)
                if plan.id_relation.iter().any(|(m, _)| *m == aid) => {}
            RegularLinkOwnerLoo::Segment(id) if anciens.contains(&id) => {}
            RegularLinkOwnerLoo::Aucun => {}
            _ => return Err("propriétaire impossible à remapper"),
        }
        if rec.classe == "CDrawTexte" {
            if !matches!(rec.proprietaire, RegularLinkOwnerLoo::Segment(_)) {
                return Err("texte sans arc propriétaire");
            }
            continue;
        }
        let extra = rec.arc_extra.ok_or("CRattach d'arc absent")?;
        let drapeau = u16::from_le_bytes([extra[0], extra[1]]);
        if drapeau == 0 {
            let point = rec.arc_point.ok_or("point de cassure absent")?;
            let x = i32::from_le_bytes(extra[2..6].try_into().unwrap());
            let y = i32::from_le_bytes(extra[6..10].try_into().unwrap());
            if x != point[0] || y != point[1] {
                return Err("coordonnées CRattach incohérentes");
            }
        } else if rec.arc_point.is_some() {
            return Err("point de cassure sans drapeau zéro");
        }
        for slot in 0..3 {
            let tid = rec.block[slot];
            if tid == 0 { continue; }
            let texte = par_id.get(&tid).ok_or("texte de slot absent")?;
            if texte.classe != "CDrawTexte"
                || texte.proprietaire != RegularLinkOwnerLoo::Segment(rec.id)
            {
                return Err("backlink de texte incohérent");
            }
        }
    }

    let mut tetes = chain.records.iter().filter(|rec| {
        rec.classe == "CDrawArc" && rec.block[3] == 0 && rec.block[4] != 0
    });
    let tete = tetes.next().ok_or("tête de chaîne absente")?;
    if tetes.next().is_some() {
        return Err("têtes de chaîne multiples");
    }
    let orientation = match tete.proprietaire {
        RegularLinkOwnerLoo::Entite(_) => RegularLinkHeadOwnerLoo::Entite,
        RegularLinkOwnerLoo::Association(_) => RegularLinkHeadOwnerLoo::Association,
        _ => return Err("propriétaire de tête invalide"),
    };
    if orientation != chain.semantics.layout.head_owner {
        return Err("orientation incohérente avec le layout");
    }
    match &chain.semantics.layout.etiquette {
        RegularLinkLabelLoo::Absent if tete.block[0] != 0 => {
            return Err("étiquette absente incohérente");
        }
        RegularLinkLabelLoo::Texte(_) if tete.block[0] == 0 => {
            return Err("étiquette de tête absente");
        }
        RegularLinkLabelLoo::Auto => return Err("étiquette automatique dans le brut"),
        _ => {}
    }
    let terminaux = chain.records.iter().filter(|rec| {
        rec.classe == "CDrawArc" && rec.block[4] == 0
    }).count();
    if terminaux != 1 {
        return Err("terminal de chaîne absent ou multiple");
    }
    Ok(())
}

/// Rejoue une chaîne fraîche. Retourne false sans assigner d'id si le repli
/// sémantique est requis ; l'appelant conserve alors son comportement historique.
pub(crate) fn plan_lien_brut(lien: &Lien, plan: &mut Plan) -> bool {
    let Some(chain) = lien.chain_loo.as_ref() else { return false };
    if chain.semantics != lien.semantique_loo() {
        return refus(lien, plan, "sémantique modifiée");
    }
    if let Err(raison) = valider(chain, plan) {
        return refus(lien, plan, raison);
    }

    let mut nouveaux: BTreeMap<i32, i32> = BTreeMap::new();
    for rec in &chain.records {
        nouveaux.insert(rec.id, plan.new_id());
    }
    let mut textes_manquants = Vec::new();
    for rec in &chain.records {
        let mut block = [0; 6];
        for k in 0..5 {
            block[k] = if rec.block[k] == 0 { 0 } else { nouveaux[&rec.block[k]] };
        }
        block[5] = match rec.proprietaire {
            RegularLinkOwnerLoo::Entite(eid) => plan.id_entite.iter()
                .find(|(m, _)| *m == eid).map(|(_, l)| *l).unwrap(),
            RegularLinkOwnerLoo::Association(aid) => plan.id_relation.iter()
                .find(|(m, _)| *m == aid).map(|(_, l)| *l).unwrap(),
            RegularLinkOwnerLoo::Segment(id) => nouveaux[&id],
            RegularLinkOwnerLoo::Aucun => 0,
            RegularLinkOwnerLoo::Inconnu(_) => unreachable!("propriétaire validé"),
        };
        let id_arc = nouveaux[&rec.id];
        if rec.classe == "CDrawArc"
            && block[3] != 0
            && block[4] == 0
            && block[..3].iter().all(|&id| id == 0)
        {
            for slot in 0..3 {
                let id_texte = plan.new_id();
                block[slot] = id_texte;
                textes_manquants.push((id_texte, slot, id_arc));
            }
        }
        let classe = classe_statique(&rec.classe).unwrap();
        // Les corps et classes ont été validés avant la première assignment :
        // push_brut ne peut plus échouer pour ces records.
        let emis = plan.push_brut(classe, rec.corps.clone(), id_arc, block,
            None, rec.arc_point, rec.arc_extra);
        assert!(emis, "corps brut validé avant émission");
    }
    for (id_texte, slot, id_arc) in textes_manquants {
        let texte = if slot == 0 { "???" } else { "" };
        plan.push_texte(id_texte, &[texte.to_string()], &[], 0, slot as u16, 0, 0, id_arc);
    }
    true
}
