//! Rejeu borné des deux RECT du propriétaire. L'absence de métadonnée garde
//! le writer générique silencieux. Une sémantique slot-1 obsolète est signalée
//! par son writer couplé ; les autres métadonnées obsolètes peuvent avertir.
//! Dans tous les cas, le repli générique reste exactement le même.

use crate::domain::model::*;
use super::super::plan::Plan;

pub(crate) fn rects_heritage_pour_ecriture(
    doc: &Document,
    h: &Heritage,
    plan: &mut Plan,
) -> Option<HeritageRectsLoo> {
    h.rect_loo.as_ref()?;
    // Une sémantique éditée est déjà signalée par le writer de dates. Ne pas
    // émettre un second avertissement pour le même motif dans ce writer couplé.
    if h.slot1_loo.as_ref().map(|s| s.frais(h)) != Some(true) {
        return None;
    }
    let geometrie = doc.rectangles_heritage_frais(h);
    if geometrie.is_none() {
        plan.avertissements.push(format!(
            "héritage {} : géométrie originale non rejouée (source, sémantique, participants, translation ou chaînes modifiés), régénération générique",
            h.id
        ));
    } else if h.rect_loo.as_ref().is_some_and(|r| {
        r.translation_exacte().iter().any(|v| v.fract() != 0.0)
    }) {
        plan.avertissements.push(format!(
            "héritage {} : la partie fractionnaire de la translation ne peut pas être conservée dans les RECT entiers du .loo",
            h.id
        ));
    }
    geometrie
}
