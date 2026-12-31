//! Peinture des entités MCD/UML/MLD et des flèches FK.
use super::*;

fn separateur_methodes_uml_visible(mode_uml: i32) -> bool {
    mode_uml == 0
}

pub(crate) fn dessine_entites(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, vt, vr, uml, mld, fond_uml, fond_mld, bleu_fk, decal_ombre, coul_ombre, tables_mld, re, trait_, rect_mld, .. } = ctx;
    // --- Entités (au-dessus des liens) ---
    for e in &etat.doc.entites {
        if mld && e.uml_loo.is_some() {
            continue;
        }
        if e.uml_loo.is_some() {
            super::uml::dessine_lien_parent(ctx, e);
        }
        let r = re(rect_de(e, vt, vr));
        let en_cours = etat.heritage_parent_courant == Some(e.id)
            || etat.lien_entite_courante == Some(e.id);
        let bord = if etat.selection.contient(Cible::Entite(e.id)) || en_cours {
            Stroke::new(if en_cours { 2.5_f32 } else { 1.5_f32 } * zoom, pal.selection)
        } else {
            trait_(1.5)
        };
        if uml {
            // --- Rendu UML : classe à 3 compartiments (titre / attributs / méthodes) ---
            // Ombre portée (passe arg4≠0 de l'original, toutes vues confondues)
            let decal = decal_ombre * zoom;
            ui.painter().rect_filled(
                Rect::from_min_size(r.min + egui::vec2(decal, decal), r.size()),
                0.0, coul_ombre);
            ui.painter().rect_filled(r, 0.0, fond_uml);
            ui.painter().rect_stroke(r, 0.0, bord);
            // La classe de dessin décide de la hauteur : m_a14 pour une
            // CDrawEntiteUML, m_530 pour une CDrawEntite même en vue UML.
            let h_entete = etat.doc.hauteur_entete_pour(e) as f32 * zoom;
            // Titre avec préfixe « + » (visibilité publique UML)
            let pos_nom = Pos2::new(r.center().x, r.top() + h_entete / 2.0);
            let police_nom = egui::FontId::proportional(13.0 * zoom);
            let nom_uml = format!("+ {}", e.nom);
            ui.painter().text(pos_nom, egui::Align2::CENTER_CENTER, &nom_uml, police_nom.clone(), pal.texte);
            ui.painter().text(pos_nom + egui::vec2(0.4, 0.0), egui::Align2::CENTER_CENTER, &nom_uml, police_nom, pal.texte);
            // Filet de séparation sous le titre
            ui.painter().line_segment(
                [Pos2::new(r.left(), r.top() + h_entete), Pos2::new(r.right(), r.top() + h_entete)],
                trait_(1.0));
            // Attributs avec préfixe « + » et type aligné à droite
            if vr {
                for (i, rub) in e.rubriques.iter().enumerate() {
                    let py = r.top() + h_entete + 12.0 * zoom + i as f32 * 14.0 * zoom;
                    if py < r.bottom() - 2.0 {
                        let court = rub.type_r.affiche_court(rub.taille);
                        let nom_attr = format!("+ {}", rub.nom);
                        let pos_rub = Pos2::new(r.left() + 4.0 * zoom, py);
                        let police_rub = egui::FontId::proportional(11.0 * zoom);
                        ui.painter().text(pos_rub, egui::Align2::LEFT_CENTER,
                            &nom_attr, police_rub.clone(), pal.texte);
                        // Type aligné à droite (toujours visible en UML)
                        ui.painter().text(Pos2::new(r.right() - 4.0 * zoom, py), egui::Align2::RIGHT_CENTER,
                            court, egui::FontId::proportional(10.0 * zoom), pal.texte_secondaire);
                    }
                }
            }
            // Le second filet n'existe qu'en UML Standard. Sa position exacte
            // dépend du rectangle ajusté par slot118, encore distinct du rect brut.
            if separateur_methodes_uml_visible(etat.doc.mode_uml) {
                let y_sep = r.top() + h_entete + 12.0 * zoom + e.rubriques.len() as f32 * 14.0 * zoom + 4.0 * zoom;
                if y_sep < r.bottom() - 4.0 * zoom {
                    ui.painter().line_segment(
                        [Pos2::new(r.left(), y_sep), Pos2::new(r.right(), y_sep)],
                        trait_(1.0));
                }
            }
        } else if mld {
            // --- Rendu MLD : table relationnelle grise (crow's foot) ---
            // Nom de table en gras en haut, colonnes PK soulignées,
            // colonnes FK en bleu italique, colonnes normales en noir.
            let nom_table = crate::domain::iogen::normalise(&e.nom);
            let table = tables_mld.get(&nom_table);
            let r = re(rect_mld(e));
            ui.painter().rect_filled(r, 0.0, fond_mld);
            ui.painter().rect_stroke(r, 0.0, bord);
            let h_entete = etat.doc.hauteur_entete as f32 * zoom;
            // Nom de la table en gras (double tracé comme en MCD)
            let pos_nom = Pos2::new(r.center().x, r.top() + h_entete / 2.0);
            let police_nom = egui::FontId::proportional(13.0 * zoom);
            ui.painter().text(pos_nom, egui::Align2::CENTER_CENTER, &nom_table, police_nom.clone(), pal.texte);
            ui.painter().text(pos_nom + egui::vec2(0.4, 0.0), egui::Align2::CENTER_CENTER, &nom_table, police_nom, pal.texte);
            // Filet sous l'en-tête
            ui.painter().line_segment(
                [Pos2::new(r.left(), r.top() + h_entete), Pos2::new(r.right(), r.top() + h_entete)],
                trait_(1.0));
            // Colonnes depuis la vue MLD dérivée (PK soulignées, FK bleu italique)
            if let Some(table) = table {
                for (i, col) in table.colonnes.iter().enumerate() {
                    let py = r.top() + h_entete + 12.0 * zoom + i as f32 * 14.0 * zoom;
                    if py >= r.bottom() - 2.0 { break; }
                    let pos_col = Pos2::new(r.left() + 4.0 * zoom, py);
                    let police_col = egui::FontId::proportional(11.0 * zoom);
                    let couleur_col = if col.est_fk { bleu_fk } else { pal.texte };
                    ui.painter().text(pos_col, egui::Align2::LEFT_CENTER,
                        &col.nom, police_col.clone(), couleur_col);
                    // PK : soulignée
                    if col.est_pk {
                        let largeur = ui.painter().layout_no_wrap(col.nom.clone(), police_col, couleur_col).rect.width();
                        ui.painter().line_segment(
                            [pos_col + egui::vec2(0.0, 6.0 * zoom), pos_col + egui::vec2(largeur, 6.0 * zoom)],
                            Stroke::new(1.0 * zoom, couleur_col));
                    }
                }
            }
        } else {
            // --- Rendu MCD : bande d'en-tête + corps aux couleurs du document,
            // ombre portée, nom en gras, filet sous l'en-tête ---
            // REA 2026-12-27 : scratchpad/rea-render-entite-findings.md §2
            // (deux FillRect si couleur en-tête ≠ couleur corps, passe ombre
            // arg4≠0 décalée de m_8+1). Bande : m_530 pour CDrawEntite,
            // m_a14 pour CDrawEntiteUML, selon la classe et non la vue.
            let h_entete = etat.doc.hauteur_entete_pour(e) as f32 * zoom;
            // Ombre portée (passe arg4≠0 de l'original)
            let decal = decal_ombre * zoom;
            ui.painter().rect_filled(
                Rect::from_min_size(r.min + egui::vec2(decal, decal), r.size()),
                0.0, coul_ombre);
            if pal.fond_entete != pal.fond_objet {
                // Deux remplissages : bande d'en-tête puis corps
                ui.painter().rect_filled(
                    Rect::from_min_size(r.min, egui::vec2(r.width(), h_entete.min(r.height()))),
                    0.0, pal.fond_entete);
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(r.left(), r.top() + h_entete.min(r.height())),
                        egui::vec2(r.width(), (r.height() - h_entete).max(0.0))),
                    0.0, pal.fond_objet);
            } else {
                ui.painter().rect_filled(r, 0.0, pal.fond_objet);
            }
            ui.painter().rect_stroke(r, 0.0, bord);
            ui.painter().line_segment(
                [Pos2::new(r.left(), r.top() + h_entete), Pos2::new(r.right(), r.top() + h_entete)],
                trait_(1.0));
            // nom en gras (faux-gras : double tracé légèrement décalé)
            let pos_nom = Pos2::new(r.center().x, r.top() + h_entete / 2.0);
            let police_nom = egui::FontId::proportional(13.0 * zoom);
            ui.painter().text(pos_nom, egui::Align2::CENTER_CENTER, &e.nom, police_nom.clone(), pal.texte);
            ui.painter().text(pos_nom + egui::vec2(0.4, 0.0), egui::Align2::CENTER_CENTER, &e.nom, police_nom, pal.texte);
            if vr {
                for (i, rub) in e.rubriques.iter().enumerate() {
                let py = r.top() + h_entete + 12.0 * zoom + i as f32 * 14.0 * zoom;
                if py < r.bottom() - 2.0 {
                    let court = rub.type_r.affiche_court(rub.taille);
                    // tronque le nom pour ne pas chevaucher la colonne type
                    let max_nom = if etat.voir_types {
                        (((r.width() - 16.0 * zoom) / (6.5 * zoom)) as usize)
                            .saturating_sub(court.chars().count() + 2)
                    } else { usize::MAX };
                    let mut nom = rub.nom.clone();
                    if nom.chars().count() > max_nom && max_nom > 3 {
                        nom = nom.chars().take(max_nom - 1).collect::<String>() + "…";
                    }
                    let pos_rub = Pos2::new(r.left() + 4.0 * zoom, py);
                    let police_rub = egui::FontId::proportional(11.0 * zoom);
                    ui.painter().text(pos_rub, egui::Align2::LEFT_CENTER,
                        nom.clone(), police_rub.clone(), pal.texte);
                    // rubrique clé : soulignée, comme dans l'original (pas d'emoji)
                    if rub.identifiant {
                        let largeur = ui.painter().layout_no_wrap(nom, police_rub, pal.texte).rect.width();
                        ui.painter().line_segment(
                            [pos_rub + egui::vec2(0.0, 6.0 * zoom), pos_rub + egui::vec2(largeur, 6.0 * zoom)],
                            trait_(1.0));
                    }
                    // colonne « type » à droite (toggle Affichage > Types)
                    if etat.voir_types {
                        ui.painter().text(Pos2::new(r.right() - 4.0 * zoom, py), egui::Align2::RIGHT_CENTER,
                            court, egui::FontId::proportional(10.0 * zoom), pal.texte_secondaire);
                    }
                }
                }
            }
        }
    }
}
pub(crate) fn dessine_fleches_fk_mld(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, mld, tables_mld, rect_mld, ve, .. } = ctx;
    // --- Flèches FK en MLD : de la table ayant la FK vers la table référencée ---
    if mld {
        for e in &etat.doc.entites {
            if e.uml_loo.is_some() {
                continue;
            }
            let nom_source = crate::domain::iogen::normalise(&e.nom);
            let Some(table) = tables_mld.get(&nom_source) else { continue };
            if table.fks.is_empty() { continue; }
            let r_source = rect_mld(e);
            for fk in &table.fks {
                // Trouve l'entité cible par son nom normalisé
                let Some(cible) = etat.doc.entites.iter()
                    .find(|ec| ec.uml_loo.is_none()
                        && crate::domain::iogen::normalise(&ec.nom) == fk.table_ref)
                else { continue };
                let r_cible = rect_mld(cible);
                // Point de départ : bord de la table source vers la cible
                let bord_src = ve(intersection_bord(r_source.center(), r_cible.center(), r_source));
                // Point d'arrivée : bord de la table cible vers la source
                let bord_dst = ve(intersection_bord(r_cible.center(), r_source.center(), r_cible));
                let stroke_fk = Stroke::new(1.2 * zoom, pal.bord);
                ui.painter().line_segment([bord_src, bord_dst], stroke_fk);
                // Pointe de flèche à l'arrivée (côté table référencée)
                dessine_pointe(ui.painter(), bord_src, bord_dst, &pal, zoom);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::separateur_methodes_uml_visible;

    #[test]
    fn second_filet_uml_reserve_au_standard() {
        assert!(separateur_methodes_uml_visible(0));
        assert!(!separateur_methodes_uml_visible(1));
        assert!(!separateur_methodes_uml_visible(2));
    }
}
