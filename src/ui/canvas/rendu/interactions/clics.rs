//! Clics primaires et secondaires : création, sélection, cassure et contraintes.
use super::*;

pub(crate) fn gere_clics(ctx: ContexteClics<'_>) -> bool {
    let ContexteClics { etat, reponse, pos_doc, pos_doc_aim, espace, mods, zoom, vt, vr, mut modifie } = ctx;
    if reponse.clicked() && !espace {
        if let Some(p) = pos_doc {
            match etat.outil {
                Outil::Selection => {
                    let cible = cible_sous(p, &etat.doc, vt, vr, etat.formalisme, etat.voir_illustrations);
                    if mods.shift {
                        // Maj+clic : ajoute ou retire l'objet de la sélection
                        if let Some(c) = cible {
                            etat.selection.basculer(c);
                        }
                    } else if let Some(c) = cible {
                        etat.selection.definir(c);
                    } else {
                        etat.selection.effacer();
                    }
                }
                Outil::Entite => {
                    if let Some(pa) = pos_doc_aim {
                        etat.doc.ajouter_entite(pa.x, pa.y);
                        modifie = true;
                    }
                }
                Outil::Association => {
                    if let Some(pa) = pos_doc_aim {
                        etat.doc.ajouter_association(pa.x, pa.y);
                        modifie = true;
                    }
                }
                Outil::Heritage => {
                    // Étape 1 : le parent ; Étape 2 : chaque enfant (re-clic parent = fin)
                    if let Some(id) = entite_sous(p, &etat.doc, vt, vr) {
                        match etat.heritage_parent_courant {
                            None => etat.heritage_parent_courant = Some(id),
                            Some(pid) if pid == id => etat.heritage_parent_courant = None,
                            Some(pid) => {
                                let hid = etat.doc.heritage_parent(pid);
                                etat.doc.heritage_ajouter_enfant(hid, id);
                                modifie = true;
                            }
                        }
                    }
                }
                Outil::Lien => {
                    // Étape 1 : l'entité ; Étape 2 : l'association
                    if let Some(id) = entite_sous(p, &etat.doc, vt, vr) {
                        etat.lien_entite_courante = Some(id);
                    } else if let Some(aid) = association_sous(p, &etat.doc) {
                        if let Some(eid) = etat.lien_entite_courante {
                            etat.doc.ajouter_lien(eid, aid);
                            etat.lien_entite_courante = None;
                            modifie = true;
                        }
                    }
                }
                Outil::Cassure => {
                    // Clic près d'un point existant : rien (le glisser gère le déplacement).
                    // Clic sur un lien : ajouter un point de cassure à la position du clic,
                    // inséré au bon endroit dans la polyligne (projection sur les segments).
                    if cassure_sous(p, &etat.doc, 10.0 / zoom).is_some() {
                        // Point existant : le drag_started gérera le déplacement.
                    } else if let Some(c) = cible_sous(p, &etat.doc, vt, vr, etat.formalisme, etat.voir_illustrations) {
                        if let Cible::Lien(lid) = c {
                            // D'abord lire les extrémités (borrow immutable),
                            // puis muter le lien (borrow mutable).
                            let extremites = etat.doc.liens.iter().find(|l| l.id == lid)
                                .and_then(|l| {
                                    let e = etat.doc.entite(l.entite_id)?;
                                    let a = etat.doc.association(l.association_id)?;
                                    let ce = rect_de(e, vt, vr).center();
                                    let ca = rect_de_assoc(a).center();
                                    let bord_e = intersection_bord(ce, ca, rect_de(e, vt, vr));
                                    let bord_a = intersection_assoc(ca, ce, rect_de_assoc(a), a, etat.doc.mode_mcd);
                                    let mut sommets: Vec<Pos2> = vec![bord_e];
                                    for pt in &l.points {
                                        sommets.push(Pos2::new(pt[0], pt[1]));
                                    }
                                    sommets.push(bord_a);
                                    Some(sommets)
                                });
                            if let Some(sommets) = extremites {
                                // Trouver le segment le plus proche du clic
                                let mut best_seg = 0;
                                let mut best_dist = f32::MAX;
                                for seg in 0..sommets.len() - 1 {
                                    let d = distance_point_segment(p, sommets[seg], sommets[seg + 1]);
                                    if d < best_dist {
                                        best_dist = d;
                                        best_seg = seg;
                                    }
                                }
                                // Insérer après le sommet `best_seg`
                                if let Some(lien) = etat.doc.liens.iter_mut().find(|l| l.id == lid) {
                                    let insert_at = best_seg.min(lien.points.len());
                                    lien.points.insert(insert_at, [p.x, p.y]);
                                    modifie = true;
                                }
                            }
                        }
                    }
                }
                Outil::Contrainte => {
                    // Clic sur une contrainte existante : la sélectionner pour liaison
                    // Clic sur entité/association : basculer le lien avec la contrainte courante
                    // Clic sur le vide : créer une nouvelle contrainte à cette position
                    let mut clique_contrainte = false;
                    for ill in &etat.doc.illustrations {
                        if let Illustration::Contrainte { id, x, y, .. } = ill {
                            let dx = p.x - x;
                            let dy = p.y - y;
                            if (dx * dx + dy * dy).sqrt() * zoom < 15.0 {
                                etat.contrainte_courante = Some(*id);
                                etat.selection.definir(Cible::Illustration(*id));
                                clique_contrainte = true;
                                break;
                            }
                        }
                    }
                    if !clique_contrainte {
                        if let Some(eid) = entite_sous(p, &etat.doc, vt, vr) {
                            if let Some(cid) = etat.contrainte_courante {
                                // basculer le lien
                                for ill in etat.doc.illustrations.iter_mut() {
                                    if let Illustration::Contrainte { id, liens, .. } = ill {
                                        if *id == cid {
                                            if let Some(pos) = liens.iter().position(|&l| l == eid) {
                                                liens.remove(pos);
                                            } else {
                                                liens.push(eid);
                                            }
                                            modifie = true;
                                            break;
                                        }
                                    }
                                }
                            }
                        } else if let Some(aid) = association_sous(p, &etat.doc) {
                            if let Some(cid) = etat.contrainte_courante {
                                for ill in etat.doc.illustrations.iter_mut() {
                                    if let Illustration::Contrainte { id, liens, .. } = ill {
                                        if *id == cid {
                                            if let Some(pos) = liens.iter().position(|&l| l == aid) {
                                                liens.remove(pos);
                                            } else {
                                                liens.push(aid);
                                            }
                                            modifie = true;
                                            break;
                                        }
                                    }
                                }
                            }
                        } else if let Some(pa) = pos_doc_aim {
                            // créer une nouvelle contrainte (Exclusivité par défaut = 0)
                            let id = etat.doc.next_id();
                            etat.doc.illustrations.push(Illustration::Contrainte {
                                id, x: pa.x, y: pa.y,
                                rayon: crate::domain::model::rayon_type_contrainte(0),
                                type_contrainte: 0,
                                nom: String::new(),
                                commentaire: String::new(),
                                script_sql: String::new(),
                                textes_loo: None,
                                arcs_loo: None,
                                rect_loo: None,
                                liens: Vec::new(),
                            });
                            etat.contrainte_courante = Some(id);
                            etat.selection.definir(Cible::Illustration(id));
                            modifie = true;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Clic droit : termine l'outil en cours (héritage / lien), comme la touche Échap —
    // la barre d'état l'annonce (« Clic droit ou Échap pour terminer »).
    if reponse.secondary_clicked() {
        // Clic droit sur un point de cassure : le supprimer
        let mut cassure_supprimee = false;
        if let Some(p) = pos_doc {
            if let Some((lid, index)) = cassure_sous(p, &etat.doc, 10.0 / zoom) {
                if let Some(lien) = etat.doc.liens.iter_mut().find(|l| l.id == lid) {
                    if index < lien.points.len() {
                        lien.points.remove(index);
                        modifie = true;
                        cassure_supprimee = true;
                    }
                }
            }
        }
        if !cassure_supprimee {
        match etat.outil {
            Outil::Heritage | Outil::Lien | Outil::Contrainte => {
                etat.choisir_outil(Outil::Selection);
                etat.contrainte_courante = None;
            }
            // clic droit pendant un tracé multi-clics : termine l'objet (comme le double-clic)
            Outil::Ligne | Outil::Fleche if etat.trace_clic_en_cours => {
                terminer_trace_ligne(etat, &mut modifie);
                etat.choisir_outil(Outil::Selection);
            }
            _ => {}
        }
        }
    }

    modifie
}

