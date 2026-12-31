//! Passe « illustrations » : textes décoratifs, polylignes, formes, images,
//! contraintes d'intégrité et CIF, avec leurs arcs et textes associés.
//! Extrait de serialize.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use super::super::plan::{W, Plan};
use super::super::templates::*;
use super::cibles::{loo_entite, loo_relation};
use super::contrainte_textes::plan_textes_contrainte;
use super::contrainte_arcs::plan_arcs_contrainte_bruts;
use super::contrainte_rect::rect_contrainte_pour_ecriture;
use super::illustration_textes::{plan_crayon_textes_bruts, plan_trace_textes_bruts};
use super::titre::plan_titre;

pub(crate) fn plan_illustrations(illustrations: &[Illustration], plan: &mut Plan) {
    // Format établi par rétro-ingénierie (désassemblage + vérification pixel par
    // pixel sous Wine sur scratchpad/illus.loo) : une polyligne = une chaîne de
    // records CDrawTrait/CDrawFleche, UN sommet par record (extra CRattach de
    // phase 2 : u16 0 + x + y + i32 0), chaînés par m360 (slot 4) / m368
    // (slot 5) ; la tête de chaîne porte 3 textes (nom, vide, vide) et l'original
    // ne dessine qu'une pointe de flèche, au dernier sommet de la chaîne.
    let mut n_trait = 0;
    let mut n_fleche = 0;
    let mut n_rect = 0;
    let mut n_ellipse = 0;
    for ill in illustrations {
        match ill {
            Illustration::Texte { x, y, texte, .. } => {
                let id_t = plan.new_id();
                plan.push_texte(id_t, &[texte.clone()], &[], 0, 0,
                    *x as i32, *y as i32, 0);
            }
            Illustration::Ligne { points, textes_attaches, .. }
            | Illustration::Fleche { points, textes_attaches, .. } => {
                let est_fleche = matches!(ill, Illustration::Fleche { .. });
                if points.len() < 2 {
                    plan.avertissements.push(
                        "illustration ligne/flèche à moins de 2 points ignorée".into());
                    continue;
                }
                let classe = if est_fleche { "CDrawFleche" } else { "CDrawTrait" };
                let base = if est_fleche { BASE_FLECHE } else { BASE_TRAIT };
                let nom = if est_fleche {
                    n_fleche += 1;
                    format!("Flèche {}", n_fleche)
                } else {
                    n_trait += 1;
                    format!("Trait {}", n_trait)
                };
                if !textes_attaches.is_empty() {
                    match plan_trace_textes_bruts(
                        classe, base, points, textes_attaches, plan,
                    ) {
                        Ok(()) => continue,
                        Err(erreur) => plan.avertissements.push(format!(
                            "{classe} : {erreur} ; textes attachés non préservés",
                        )),
                    }
                }
                // ids : un par sommet, puis les 3 textes de la tête de chaîne
                let ids: Vec<i32> = (0..points.len()).map(|_| plan.new_id()).collect();
                let id_nom = plan.new_id();
                let id_milieu = plan.new_id();
                let id_vide = plan.new_id();
                // corps phase 1 : 5×i32 de style ((1,0,0,0,0) observé)
                let mut w = W::new();
                for v in [1, 0, 0, 0, 0] { w.i32(v); }
                let corps = w.b.clone();
                for (i, p) in points.iter().enumerate() {
                    let bloc = [
                        if i == 0 { id_nom } else { 0 },
                        if i == 0 { id_milieu } else { 0 },
                        if i == 0 { id_vide } else { 0 },
                        if i == 0 { 0 } else { ids[i - 1] },          // m360
                        if i + 1 < ids.len() { ids[i + 1] } else { 0 }, // m368
                        0,
                    ];
                    plan.push(classe, base, ids[i], &corps, bloc);
                    if let Some(dernier) = plan.records.last_mut() {
                        dernier.sommet = Some([p[0] as i32, p[1] as i32]);
                    }
                }
                // textes de la tête (nom, vide, vide) — forme observée dans illus.loo
                plan.push_texte(id_nom, &[nom], &[], 0, 0, 0, 0, ids[0]);
                plan.push_texte(id_milieu, &[String::new()], &[], 0, 1, 0, 0, ids[0]);
                plan.push_texte(id_vide, &[String::new()], &[], 0, 2, 0, 0, ids[0]);
            }
            Illustration::Rectangle { x1, y1, x2, y2, .. } => {
                n_rect += 1;
                let id_r = plan.new_id();
                let id_nom = plan.new_id();
                let id_milieu = plan.new_id();
                let id_vide = plan.new_id();
                let l = x1.min(*x2) as i32;
                let t = y1.min(*y2) as i32;
                let r = x1.max(*x2) as i32;
                let b = y1.max(*y2) as i32;
                let mut w = W::new();
                w.u16(0); // constante observée
                for v in [l, t, r, b] { w.i32(v); }
                // style observé : (1, 0, 0, 0, largeur plume 5, couleur 0xC0C0C0)
                for v in [1, 0, 0, 0, 5, 0x00C0C0C0] { w.i32(v); }
                plan.push("CDrawRectangle", BASE_RECTANGLE, id_r, &w.b,
                    [id_nom, id_milieu, id_vide, 0, 0, 0]);
                plan.push_texte(id_nom, &[format!("Rectangle {}", n_rect)], &[], 0, 0, 0, 0, id_r);
                plan.push_texte(id_milieu, &[String::new()], &[], 0, 1, 0, 0, id_r);
                plan.push_texte(id_vide, &[String::new()], &[], 0, 2, 0, 0, id_r);
            }
            Illustration::Ellipse { x1, y1, x2, y2, .. } => {
                n_ellipse += 1;
                let id_e = plan.new_id();
                let id_nom = plan.new_id();
                let id_milieu = plan.new_id();
                let id_vide = plan.new_id();
                let l = x1.min(*x2) as i32;
                let t = y1.min(*y2) as i32;
                let r = x1.max(*x2) as i32;
                let b = y1.max(*y2) as i32;
                let mut w = W::new();
                w.u16(0);
                for v in [l, t, r, b] { w.i32(v); }
                // style observé : (1, 0, 0, largeur plume 5, couleur 0xC0C0C0)
                for v in [1, 0, 0, 5, 0x00C0C0C0] { w.i32(v); }
                plan.push("CDrawEllipse", BASE_ELLIPSE, id_e, &w.b,
                    [id_nom, id_milieu, id_vide, 0, 0, 0]);
                plan.push_texte(id_nom, &[format!("Ellipse {}", n_ellipse)], &[], 0, 0, 0, 0, id_e);
                plan.push_texte(id_milieu, &[String::new()], &[], 0, 1, 0, 0, id_e);
                plan.push_texte(id_vide, &[String::new()], &[], 0, 2, 0, 0, id_e);
            }
            Illustration::Crayon { points, textes_attaches, .. } => {
                if points.is_empty() {
                    plan.avertissements.push("illustration crayon sans point ignorée".into());
                    continue;
                }
                if !textes_attaches.is_empty() {
                    match plan_crayon_textes_bruts(points, textes_attaches, plan) {
                        Ok(()) => continue,
                        Err(erreur) => plan.avertissements.push(format!(
                            "CDrawCrayon : {erreur} ; textes attachés non préservés",
                        )),
                    }
                }
                let id_c = plan.new_id();
                let ox = points[0][0] as i32;
                let oy = points[0][1] as i32;
                let mut w = W::new();
                for v in [0, 1, 0] { w.i32(v); } // observé
                w.i32(ox);
                w.i32(oy);
                w.i32(points.len() as i32);
                for p in points {
                    // points RELATIFS à l'origine (vérifié sous Wine)
                    w.i32(p[0] as i32 - ox);
                    w.i32(p[1] as i32 - oy);
                }
                plan.push("CDrawCrayon", BASE_CRAYON, id_c, &w.b, [0; 6]);
            }
            Illustration::Image { x1, y1, x2, y2, chemin, .. } => {
                let id_i = plan.new_id();
                let id_nom = plan.new_id();
                let id_milieu = plan.new_id();
                let id_vide = plan.new_id();
                let l = x1.min(*x2) as i32;
                let t = y1.min(*y2) as i32;
                let r = x1.max(*x2) as i32;
                let b = y1.max(*y2) as i32;
                let mut w = W::new();
                w.u16(0); // constante observée
                for v in [l, t, r, b] { w.i32(v); }
                w.bom(chemin);
                // style observé sur sonde minimale : (1, 0, 0, 0xC0C0C0)
                for v in [1, 0, 0, 0x00C0C0C0] { w.i32(v); }
                w.bom(""); // @+0x3b8 (vide observé)
                w.i32(0); // @+0x3c0
                plan.push("CDrawImage", BASE_IMAGE, id_i, &w.b,
                    [id_nom, id_milieu, id_vide, 0, 0, 0]);
                plan.push_texte(id_nom, &[format!("Image")], &[], 0, 0, 0, 0, id_i);
                plan.push_texte(id_milieu, &[String::new()], &[], 0, 1, 0, 0, id_i);
                plan.push_texte(id_vide, &[String::new()], &[], 0, 2, 0, 0, id_i);
            }
            Illustration::Prof { x1, y1, x2, y2, px, py, style1, .. } => {
                let id_p = plan.new_id();
                let id_nom = plan.new_id();
                let id_milieu = plan.new_id();
                let id_vide = plan.new_id();
                let l = x1.min(*x2) as i32;
                let t = y1.min(*y2) as i32;
                let r = x1.max(*x2) as i32;
                let b = y1.max(*y2) as i32;
                let mut w = W::new();
                w.u16(0);
                for v in [l, t, r, b] { w.i32(v); }
                w.i32(*px as i32);
                w.i32(*py as i32);
                w.i32(*style1); // style1 (@+0x3b8) : image + côté flèche
                w.i32(0); // style2 (@+0x3bc)
                plan.push("CDrawProf", BASE_PROF, id_p, &w.b,
                    [id_nom, id_milieu, id_vide, 0, 0, 0]);
                plan.push_texte(id_nom, &[format!("Prof")], &[], 0, 0, 0, 0, id_p);
                plan.push_texte(id_milieu, &[String::new()], &[], 0, 1, 0, 0, id_p);
                plan.push_texte(id_vide, &[String::new()], &[], 0, 2, 0, 0, id_p);
            }
            Illustration::Regle { x1, y1, x2, y2, .. } => {
                let id_r = plan.new_id();
                let id_nom = plan.new_id();
                let id_milieu = plan.new_id();
                let id_vide = plan.new_id();
                let l = x1.min(*x2) as i32;
                let t = y1.min(*y2) as i32;
                let r = x1.max(*x2) as i32;
                let b = y1.max(*y2) as i32;
                let mut w = W::new();
                w.u16(0);
                for v in [l, t, r, b] { w.i32(v); }
                // style observé sur sonde : (1, 0, 0)
                for v in [1, 0, 0] { w.i32(v); }
                plan.push("CDrawRegle", BASE_REGLE, id_r, &w.b,
                    [id_nom, id_milieu, id_vide, 0, 0, 0]);
                plan.push_texte(id_nom, &[format!("Règle")], &[], 0, 0, 0, 0, id_r);
                plan.push_texte(id_milieu, &[String::new()], &[], 0, 1, 0, 0, id_r);
                plan.push_texte(id_vide, &[String::new()], &[], 0, 2, 0, 0, id_r);
            }
            Illustration::Titre { .. } => {
                let id_t = plan.new_id();
                let id_nom = plan.new_id();
                let id_milieu = plan.new_id();
                let id_vide = plan.new_id();
                plan_titre(ill, id_t, id_nom, id_milieu, id_vide, plan);
            }
            Illustration::Contrainte {
                id, x, y, rayon, type_contrainte, nom, commentaire, script_sql,
                textes_loo, arcs_loo, rect_loo, liens, ..
            } => {
                let id_c = plan.new_id();
                let id_nom = plan.new_id();
                let id_type = plan.new_id();
                let id_comment = plan.new_id();
                let mut w = W::new();
                w.u16(0);
                // position 2×i32 (@+0x3d8)
                w.i32(*x as i32);
                w.i32(*y as i32);
                // RAYON du cercle (@+0x3e0) — pas le type !
                // Le type est dans l'élément m110 du CDrawTexte slot 1.
                w.i32(*rayon);
                let rect = rect_contrainte_pour_ecriture(
                    *id, *x, *y, *rayon, *type_contrainte, nom, commentaire,
                    script_sql, rect_loo.as_ref(), plan,
                );
                for v in rect { w.i32(v); }
                plan.push("CDrawContrainte", BASE_CONTRAINTE, id_c, &w.b,
                    [id_nom, id_type, id_comment, 0, 0, 0]);
                plan_textes_contrainte(
                    plan, id_nom, id_type, id_comment, id_c, nom, commentaire,
                    script_sql, *type_contrainte, textes_loo.as_ref(),
                );
                if plan_arcs_contrainte_bruts(*id, id_c, liens, arcs_loo.as_ref(), plan) {
                    continue;
                }

                // Arcs CDrawArcContrainte jumeaux pour chaque entité/association liée.
                // Structure observée : paire d'arcs dont l'un a pour propriétaire
                // la contrainte (jumeau en slot 3) et l'autre la cible (jumeau en slot 4).
                for &cible_model in liens {
                    let id_cible = loo_entite(cible_model, plan)
                        .or_else(|| loo_relation(cible_model, plan));
                    let Some(id_cible) = id_cible else {
                        plan.avertissements.push(format!(
                            "contrainte {} : cible {} introuvable, lien ignoré", id_c, cible_model));
                        continue;
                    };
                    let id_arc_cible = plan.new_id(); // propriétaire = cible
                    let id_arc_ct = plan.new_id();    // propriétaire = contrainte
                    // 3 textes vides par arc (slots 0,1,2)
                    let id_t1 = plan.new_id();
                    let id_t2 = plan.new_id();
                    let id_t3 = plan.new_id();
                    let id_t4 = plan.new_id();
                    let id_t5 = plan.new_id();
                    let id_t6 = plan.new_id();
                    // corps d'arc : 3×i32 nuls + étiquette vide (même forme que CDrawArc)
                    let mut wa = W::new();
                    wa.i32(0); wa.i32(0); wa.i32(0);
                    wa.bom("");
                    let corps_arc = wa.b.clone();
                    // arc côté cible : jumeau en slot 4, propriétaire = cible
                    plan.push("CDrawArcContrainte", BASE_ARC, id_arc_cible, &corps_arc,
                        [id_t1, id_t2, id_t3, 0, id_arc_ct, id_cible]);
                    // arc côté contrainte : jumeau en slot 3, propriétaire = contrainte
                    plan.push("CDrawArcContrainte", BASE_ARC, id_arc_ct, &corps_arc,
                        [id_t4, id_t5, id_t6, id_arc_cible, 0, id_c]);
                    // textes vides des slots
                    for (tid, slot, owner) in [
                        (id_t1, 0, id_arc_cible), (id_t2, 1, id_arc_cible), (id_t3, 2, id_arc_cible),
                        (id_t4, 0, id_arc_ct), (id_t5, 1, id_arc_ct), (id_t6, 2, id_arc_ct),
                    ] {
                        plan.push_texte(tid, &[String::new()], &[], 0, slot, 0, 0, owner);
                    }
                }
            }
            Illustration::Cif { x, y, rayon, type_cif, nom, commentaire, liens, .. } => {
                // CIF (CDrawCif + CDrawArcCif) — format REA 2026-12-27.
                // Corps 38 o : u16 + centre 2×i32 + rayon i32 + rect 4×i32 + 2×i32 flags.
                // REA : scratchpad/rea-cif-findings.md §1.
                let id_c = plan.new_id();
                let id_nom = plan.new_id();
                let id_type = plan.new_id();
                let id_comment = plan.new_id();
                let mut w = W::new();
                w.u16(0);
                w.i32(*x as i32);  // centre x (@+0x390)
                w.i32(*y as i32);  // centre y (@+0x394)
                w.i32(*rayon);     // rayon (@+0x398)
                // rect englobant (@+0x39c) = centre ± (30, rayon)
                let rx = 30i32;
                let ry = *rayon;
                w.i32(*x as i32 - rx);
                w.i32(*y as i32 - ry);
                w.i32(*x as i32 + rx);
                w.i32(*y as i32 + ry);
                w.i32(1); // flag @+0x3ac
                w.i32(0); // flag @+0x3b0
                plan.push("CDrawCif", BASE_CONTRAINTE, id_c, &w.b,
                    [id_nom, id_type, id_comment, 0, 0, 0]);
                plan.push_texte(id_nom, &[nom.clone()], &[], 0, 0, 0, 0, id_c);
                let el_type = Plan::element_type_cif(*type_cif);
                plan.push_texte(id_type, &[String::new()], &el_type, 1, 1, 0, 0, id_c);
                plan.push_texte(id_comment, &[commentaire.clone()], &[], 0, 2, 0, 0, id_c);

                // Liens CIF : chaînes de 2 arcs CDrawArcCif (format = CDrawArc).
                // Marqueur genre 4 sur le texte block[1] de l'arc de tête.
                for cl in liens {
                    let id_cible = loo_entite(cl.cible_id, plan)
                        .or_else(|| loo_relation(cl.cible_id, plan));
                    let Some(id_cible) = id_cible else {
                        plan.avertissements.push(format!(
                            "CIF {} : cible {} introuvable, lien ignoré", id_c, cl.cible_id));
                        continue;
                    };
                    let id_arc_tete = plan.new_id();  // propriétaire = cercle CIF
                    let id_arc_queue = plan.new_id(); // propriétaire = cible
                    let id_t1 = plan.new_id();
                    let id_t2 = plan.new_id(); // porte le marqueur genre 4
                    let id_t3 = plan.new_id();
                    let id_t4 = plan.new_id();
                    let id_t5 = plan.new_id();
                    let id_t6 = plan.new_id();
                    let mut wa = W::new();
                    wa.i32(0); wa.i32(0); wa.i32(0);
                    wa.bom("");
                    let corps_arc = wa.b.clone();
                    // arc tête : block[3]=0, block[4]=queue, block[5]=cercle
                    plan.push("CDrawArcCif", BASE_ARC, id_arc_tete, &corps_arc,
                        [id_t1, id_t2, id_t3, 0, id_arc_queue, id_c]);
                    // arc queue : block[3]=tête, block[4]=0, block[5]=cible
                    plan.push("CDrawArcCif", BASE_ARC, id_arc_queue, &corps_arc,
                        [id_t4, id_t5, id_t6, id_arc_tete, 0, id_cible]);
                    // textes vides
                    plan.push_texte(id_t1, &[String::new()], &[], 0, 0, 0, 0, id_arc_tete);
                    // marqueur genre 4 : champ 39=4, 40=2, 51=type, 52=rôle, 55=lissage
                    let el_marqueur = Plan::element_cif_marker(*type_cif, cl.est_entite, cl.lissage);
                    plan.push_texte(id_t2, &[String::new()], &el_marqueur, 1, 1, 0, 0, id_arc_tete);
                    plan.push_texte(id_t3, &[String::new()], &[], 0, 2, 0, 0, id_arc_tete);
                    plan.push_texte(id_t4, &[String::new()], &[], 0, 0, 0, 0, id_arc_queue);
                    plan.push_texte(id_t5, &[String::new()], &[], 0, 1, 0, 0, id_arc_queue);
                    plan.push_texte(id_t6, &[String::new()], &[], 0, 2, 0, 0, id_arc_queue);
                }
            }
        }
    }
}
