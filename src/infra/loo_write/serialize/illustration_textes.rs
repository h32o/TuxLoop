//! Réémission ciblée des textes attachés aux illustrations tracées.
//! Responsabilité : valider tout le groupe, remapper les ids dans les deux sens,
//! puis rejouer les corps v51 sans générer de textes synthétiques en double.

use crate::domain::model::SommetTextesLoo;
use std::collections::HashSet;
use super::super::plan::{Plan, W};
use super::super::templates::BASE_CRAYON;

struct Remap {
    proprietaires: Vec<i32>,
    textes: Vec<[Option<i32>; 3]>,
}

fn preparer(
    proprietaires: &[SommetTextesLoo],
    nombre_attendu: usize,
    plan: &mut Plan,
) -> Result<Remap, String> {
    if nombre_attendu == 0 || proprietaires.len() != nombre_attendu {
        return Err(format!(
            "{} groupes de textes pour {nombre_attendu} propriétaires",
            proprietaires.len(),
        ));
    }

    let mut ids_proprietaires = HashSet::new();
    for proprietaire in proprietaires {
        let id = proprietaire.proprietaire_id;
        if id == 0 || !ids_proprietaires.insert(id) {
            return Err(format!("propriétaire {id} : identifiant nul ou dupliqué"));
        }
    }

    let mut ids_textes = HashSet::new();
    for proprietaire in proprietaires {
        for slot in 0..3 {
            let Some(texte) = proprietaire.slots[slot].as_ref() else { continue };
            if texte.version != 51 {
                return Err(format!("texte {} : layout v{} non rejouable", texte.id, texte.version));
            }
            if texte.id == 0 || !ids_textes.insert(texte.id) {
                return Err(format!("texte {} : identifiant nul ou dupliqué", texte.id));
            }
            if ids_proprietaires.contains(&texte.id) {
                return Err(format!(
                    "identifiant {} partagé entre propriétaire et texte", texte.id,
                ));
            }
            if texte.corps.len() < 104 {
                return Err(format!("texte {} : corps brut sans id", texte.id));
            }
            if texte.block[..5].iter().any(|&v| v != 0)
                || texte.block[5] != proprietaire.proprietaire_id
            {
                return Err(format!(
                    "texte {} slot {slot} : backlink {} invalide",
                    texte.id, texte.block[5],
                ));
            }
        }
    }

    // Aucun id n'est consommé tant que tout le groupe n'est pas validé.
    let nouveaux_proprietaires: Vec<i32> = proprietaires.iter()
        .map(|_| plan.new_id())
        .collect();
    let mut nouveaux_textes = Vec::with_capacity(proprietaires.len());
    for proprietaire in proprietaires {
        let mut ids = [None, None, None];
        for slot in 0..3 {
            if proprietaire.slots[slot].is_some() {
                ids[slot] = Some(plan.new_id());
            }
        }
        nouveaux_textes.push(ids);
    }
    Ok(Remap { proprietaires: nouveaux_proprietaires, textes: nouveaux_textes })
}

fn emet_textes(
    proprietaires: &[SommetTextesLoo],
    remap: &Remap,
    plan: &mut Plan,
) {
    for (index, proprietaire) in proprietaires.iter().enumerate() {
        for slot in 0..3 {
            let Some(texte) = proprietaire.slots[slot].as_ref() else { continue };
            let id = remap.textes[index][slot].expect("id de texte validé");
            let mut block = texte.block;
            block[5] = remap.proprietaires[index];
            assert!(
                plan.push_brut(
                    "CDrawTexte", texte.corps.clone(), id, block, None, None, None,
                ),
                "corps CDrawTexte validé avant émission",
            );
        }
    }
}

pub(crate) fn plan_trace_textes_bruts(
    classe: &'static str,
    base: &[u8; 170],
    points: &[[f32; 2]],
    proprietaires: &[SommetTextesLoo],
    plan: &mut Plan,
) -> Result<(), String> {
    if !matches!(classe, "CDrawTrait" | "CDrawFleche") || points.len() < 2 {
        return Err(format!("chaîne {classe} invalide pour la réémission brute"));
    }
    let remap = preparer(proprietaires, points.len(), plan)?;

    let mut w = W::new();
    for v in [1, 0, 0, 0, 0] { w.i32(v); }
    for (index, point) in points.iter().enumerate() {
        let mut block = [0; 6];
        for slot in 0..3 {
            block[slot] = remap.textes[index][slot].unwrap_or(0);
        }
        block[3] = if index == 0 { 0 } else { remap.proprietaires[index - 1] };
        block[4] = if index + 1 < points.len() {
            remap.proprietaires[index + 1]
        } else {
            0
        };
        plan.push(classe, base, remap.proprietaires[index], &w.b, block);
        if let Some(dernier) = plan.records.last_mut() {
            dernier.sommet = Some([point[0] as i32, point[1] as i32]);
        }
    }
    emet_textes(proprietaires, &remap, plan);
    Ok(())
}

pub(crate) fn plan_crayon_textes_bruts(
    points: &[[f32; 2]],
    proprietaires: &[SommetTextesLoo],
    plan: &mut Plan,
) -> Result<(), String> {
    if points.is_empty() {
        return Err("Crayon sans point pour la réémission brute".into());
    }
    let remap = preparer(proprietaires, 1, plan)?;

    let ox = points[0][0] as i32;
    let oy = points[0][1] as i32;
    let mut w = W::new();
    for v in [0, 1, 0] { w.i32(v); }
    w.i32(ox);
    w.i32(oy);
    w.i32(points.len() as i32);
    for point in points {
        w.i32(point[0] as i32 - ox);
        w.i32(point[1] as i32 - oy);
    }
    let mut block = [0; 6];
    for slot in 0..3 {
        block[slot] = remap.textes[0][slot].unwrap_or(0);
    }
    plan.push("CDrawCrayon", BASE_CRAYON, remap.proprietaires[0], &w.b, block);
    emet_textes(proprietaires, &remap, plan);
    Ok(())
}
