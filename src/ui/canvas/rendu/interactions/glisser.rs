//! Glisser-sélection : déplacement, redimensionnement, cassure et marquee.
use super::*;

pub(crate) fn gere_glisser(ctx: ContexteGlisser<'_>) -> bool {
    let ContexteGlisser { ui, etat, reponse, pos_clic, pos_doc, espace, mods, zoom, vt, vr, pal, ve, rec, mut modifie } = ctx;
    // Glisser avec l'outil Sélection : déplacement des objets sélectionnés,
    // ou sélection rectangulaire si le glisser commence dans le vide.
    if etat.outil == Outil::Selection && !espace {
        // Curseur « redimensionnement horizontal » au survol d'une poignée
        if etat.mode_glisser == ModeGlisser::Rien {
            if let (Some(c), Some(pc)) = (etat.selection.unaire(), pos_clic) {
                if matches!(c, Cible::Entite(_)) {
                    if let Some(b) = etat.doc.boite_cible(c, vt, vr, etat.formalisme) {
                        if poignee_dans_rect(rec(b), pc).is_some() {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                        }
                    }
                }
            }
        }
        if reponse.drag_started_by(egui::PointerButton::Primary) {
            // Point de cassure d'abord (prioritaire sur les autres cibles)
            let cassure_drag = pos_doc.and_then(|p| cassure_sous(p, &etat.doc, 10.0 / zoom));
            if let Some((lid, index)) = cassure_drag {
                etat.mode_glisser = ModeGlisser::Cassure { lien_id: lid, index };
                etat.selection.definir(Cible::Lien(lid));
            } else {
            // Poignées de redimensionnement d'abord (bords de la sélection unaire)
            let poignee = match (etat.selection.unaire(), pos_clic) {
                (Some(c), Some(pc)) if matches!(c, Cible::Entite(_)) => {
                    etat.doc
                        .boite_cible(c, vt, vr, etat.formalisme)
                        .and_then(|b| poignee_dans_rect(rec(b), pc).map(|g| (c, g)))
                }
                _ => None,
            };
            if let Some((c, gauche)) = poignee {
                etat.mode_glisser = ModeGlisser::Redimensionnement { cible: c, gauche };
            } else if let Some(p) = pos_doc {
                match cible_sous(p, &etat.doc, vt, vr, etat.formalisme, etat.voir_illustrations) {
                    Some(c) => {
                        // si l'objet n'est pas déjà sélectionné, il rejoint ou devient la sélection
                        if !etat.selection.contient(c) {
                            if mods.shift {
                                etat.selection.basculer(c);
                            } else {
                                etat.selection.definir(c);
                            }
                        }
                        etat.mode_glisser = ModeGlisser::Deplacement;
                    }
                    None => {
                        etat.mode_glisser = ModeGlisser::Marquee;
                        etat.marquee_depart = Some(p);
                        etat.marquee_courant = Some(p);
                        if !mods.shift {
                            etat.selection.effacer();
                        }
                    }
                }
            }
            } // fin du else (pas de cassure sous le curseur)
        }
        if reponse.dragged_by(egui::PointerButton::Primary) {
            match etat.mode_glisser {
                ModeGlisser::Deplacement => {
                    let delta = reponse.drag_delta() / zoom;
                    if delta != Vec2::ZERO {
                        for c in etat.selection.cibles() {
                            if etat.doc.deplacer_cible(c, delta.x, delta.y, etat.formalisme) {
                                modifie = true;
                            }
                        }
                    }
                }
                ModeGlisser::Marquee => {
                    if let Some(p) = pos_doc {
                        etat.marquee_courant = Some(p);
                    }
                    // aperçu du rectangle de sélection
                    if let (Some(d), Some(c)) = (etat.marquee_depart, etat.marquee_courant) {
                        let r = Rect::from_two_pos(ve(d), ve(c));
                        ui.painter().rect_stroke(r, 0.0, Stroke::new(1.0, pal.selection));
                    }
                }
                ModeGlisser::Redimensionnement { cible, gauche } => {
                    if let (Some(p), Some(b)) = (pos_doc, etat.doc.boite_cible(cible, vt, vr, etat.formalisme)) {
                        if let Some(min_l) = etat.doc.largeur_min_cible(cible, vt) {
                            let (nx, nl) = if gauche {
                                // bord droit fixe : on déplace x avec la largeur
                                let droit = b.x + b.l;
                                let nl = (droit - p.x).max(min_l);
                                (droit - nl, nl)
                            } else {
                                (b.x, (p.x - b.x).max(min_l))
                            };
                            if etat.doc.redimensionner_cible(cible, nx, nl) {
                                modifie = true;
                            }
                        }
                    }
                }
                ModeGlisser::Cassure { lien_id, index } => {
                    if let Some(p) = pos_doc {
                        if let Some(lien) = etat.doc.liens.iter_mut().find(|l| l.id == lien_id) {
                            if index < lien.points.len() {
                                lien.points[index] = [p.x, p.y];
                                modifie = true;
                            }
                        }
                    }
                }
                ModeGlisser::Rien => {}
            }
        }
        if reponse.drag_stopped_by(egui::PointerButton::Primary) {
            // Magnétisme : à la fin d'un déplacement, accroche chaque objet
            // sélectionné sur la grille (delta correctif par objet)
            if etat.mode_glisser == ModeGlisser::Deplacement && etat.aimantation {
                let g = etat.doc.grille.max(1) as f32;
                for c in etat.selection.cibles() {
                    if let Some(b) = etat.doc.boite_cible(c, vt, vr, etat.formalisme) {
                        let nx = (b.x / g).round() * g;
                        let ny = (b.y / g).round() * g;
                        if nx != b.x || ny != b.y {
                            if etat.doc.deplacer_cible(c, nx - b.x, ny - b.y, etat.formalisme) {
                                modifie = true;
                            }
                        }
                    }
                }
            }
            if etat.mode_glisser == ModeGlisser::Marquee {
                if let (Some(d), Some(c)) = (etat.marquee_depart, etat.marquee_courant) {
                    let r = Rect::from_two_pos(d, c);
                    let mut nouvelle = if mods.shift {
                        etat.selection.clone()
                    } else {
                        Selection::default()
                    };
                    for e in &etat.doc.entites {
                        if rects_intersectent(r, e.boite(vt, vr)) {
                            nouvelle.entites.insert(e.id);
                        }
                    }
                    for a in &etat.doc.associations {
                        if rects_intersectent(r, a.boite()) {
                            nouvelle.associations.insert(a.id);
                        }
                    }
                    for i in &etat.doc.illustrations {
                        if etat.voir_illustrations && rects_intersectent(r, i.boite()) {
                            nouvelle.illustrations.insert(i.id());
                        }
                    }
                    etat.selection = nouvelle;
                }
            }
            etat.mode_glisser = ModeGlisser::Rien;
            etat.marquee_depart = None;
            etat.marquee_courant = None;
        }
    }

    modifie
}

