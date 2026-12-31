//! Rejeu borné des dates OLE du texte central d'un héritage. Toute source
//! inconnue ou sémantique modifiée conserve le gabarit générique existant.

use crate::domain::model::*;
use crate::infra::loo::patcher_dates_v51;
use super::super::plan::Plan;

pub(crate) fn element_contrainte(h: &Heritage, plan: &mut Plan) -> Vec<u8> {
    let mut element = Plan::element_contrainte(h.contrainte);
    let Some(brut) = h.slot1_loo.as_ref() else {
        return element;
    };
    if !brut.frais(h) {
        plan.avertissements.push(format!(
            "héritage {} : dates du texte slot 1 original non rejouées (source ou sémantique modifiés), régénération générique",
            h.id
        ));
        return element;
    }
    if !patcher_dates_v51(&mut element, &brut.dates) {
        plan.avertissements.push(format!(
            "héritage {} : gabarit du texte slot 1 invalide, dates original non rejouées",
            h.id
        ));
    }
    element
}
