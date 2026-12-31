//! Écriture d'un CDrawTitre : bundle original validé ou repli générique.
//! Responsabilité : ne jamais émettre une chaîne brute partiellement validée.

use crate::domain::model::*;
use super::super::plan::{W, Plan};
use super::super::templates::BASE_REGLE;

fn patcher_id(corps: &mut [u8], id: i32) {
    corps[100..104].copy_from_slice(&id.to_le_bytes());
}

fn patcher_rect(corps: &mut [u8], rect: [i32; 4]) {
    for (index, valeur) in rect.iter().enumerate() {
        let debut = 172 + index * 4;
        corps[debut..debut + 4].copy_from_slice(&valeur.to_le_bytes());
    }
}

fn patcher_fond(corps: &mut [u8], fond: TitreFondLoo) {
    corps[6..8].copy_from_slice(&fond.mode.to_le_bytes());
    corps[36..40].copy_from_slice(&fond.couleur.to_le_bytes());
}

fn translation_pure(source: [i32; 4], cible: [i32; 4]) -> bool {
    let dx = cible[0] as i64 - source[0] as i64;
    let dy = cible[1] as i64 - source[1] as i64;
    cible[2] as i64 - source[2] as i64 == dx
        && cible[3] as i64 - source[3] as i64 == dy
}

fn emettre_brut(
    brut: &TitreLoo,
    semantiques: &TitreSemanticsLoo,
    id_t: i32,
    ids_textes: [i32; 3],
    plan: &mut Plan,
) -> Result<(), &'static str> {
    if !version_source_titre_supportee(brut.version) {
        return Err("layout source du titre non pris en charge");
    }
    if brut.semantics.titre_id != semantiques.titre_id
        || brut.semantics.flags != semantiques.flags
        || brut.semantics.style != semantiques.style
        || brut.semantics.texte != semantiques.texte
    {
        return Err("sémantique modifiée");
    }
    let rect_modifie = brut.semantics.rect != semantiques.rect;
    let fond_modifie = brut.semantics.fond != semantiques.fond;
    if fond_modifie && brut.version != 51 {
        return Err("fond modifié sans version v51");
    }
    if fond_modifie && rect_modifie {
        return Err("rect et fond modifiés simultanément");
    }
    if rect_modifie && (brut.version != 51
        || !translation_pure(brut.semantics.rect, semantiques.rect))
    {
        return Err("rect modifié sans translation v51");
    }
    brut.valider_structure()?;

    // Toute la validation précède la première émission. Les sondes originales
    // after_move et after_style confirment ces patchs v51 disjoints et isolés.
    let mut owner = brut.owner.corps.clone();
    if rect_modifie {
        patcher_rect(&mut owner, semantiques.rect);
    }
    if fond_modifie {
        patcher_fond(&mut owner, semantiques.fond);
    }
    patcher_id(&mut owner, id_t);
    let emis = plan.push_brut(
        "CDrawTitre", owner, id_t,
        [ids_textes[0], ids_textes[1], ids_textes[2], 0, 0, 0],
        None, None, None,
    );
    assert!(emis, "corps de titre validé avant émission");
    for (slot, texte) in brut.textes.iter().enumerate() {
        let mut corps = texte.corps.clone();
        patcher_id(&mut corps, ids_textes[slot]);
        let emis = plan.push_brut(
            "CDrawTexte", corps, ids_textes[slot],
            [0, 0, 0, 0, 0, id_t], None, None, None,
        );
        assert!(emis, "texte de titre validé avant émission");
    }
    Ok(())
}

pub(crate) fn plan_titre(
    ill: &Illustration,
    id_t: i32,
    id_nom: i32,
    id_milieu: i32,
    id_vide: i32,
    plan: &mut Plan,
) {
    let Illustration::Titre {
        id, x1, y1, x2, y2, texte, style, flags, fond, titre_loo,
    } = ill else {
        unreachable!("plan_titre attend un CDrawTitre");
    };
    let rect = [
        x1.min(*x2) as i32,
        y1.min(*y2) as i32,
        x1.max(*x2) as i32,
        y1.max(*y2) as i32,
    ];
    let semantiques = TitreSemanticsLoo {
        titre_id: *id,
        flags: *flags,
        rect,
        style: *style,
        texte: texte.clone(),
        fond: *fond,
    };
    let ids_textes = [id_nom, id_milieu, id_vide];
    if let Some(brut) = titre_loo {
        match emettre_brut(brut, &semantiques, id_t, ids_textes, plan) {
            Ok(()) => return,
            Err(raison) => plan.avertissements.push(format!(
                "titre {id} : forme originale non rejouée ({raison}), régénération générique"
            )),
        }
    }

    let mut w = W::new();
    w.u16(*flags);
    for v in rect {
        w.i32(v);
    }
    for v in style.iter() {
        w.i32(*v);
    }
    let mut base = *BASE_REGLE;
    patcher_fond(&mut base, *fond);
    plan.push("CDrawTitre", &base, id_t, &w.b,
        [id_nom, id_milieu, id_vide, 0, 0, 0]);
    plan.push_texte(id_nom, &[texte.clone()], &[], 0, 0, 0, 0, id_t);
    plan.push_texte(id_milieu, &[String::new()], &[], 0, 1, 0, 0, id_t);
    plan.push_texte(id_vide, &[String::new()], &[], 0, 2, 0, 0, id_t);
}
