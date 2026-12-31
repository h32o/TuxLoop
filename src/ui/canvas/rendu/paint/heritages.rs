//! Peinture des héritages et de leurs notes de contrainte.
use super::*;

pub(crate) fn dessine_heritages(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, vt, vr, uml, mld, coul_heritage, coul_ombre, decal_ombre, ve, trait_, rect_mld, .. } = ctx;
    // --- Héritages : triangle jaune rempli portant la lettre de contrainte
    // (XT…), comme dans l'original ; trait du parent vers la base, traits du
    // sommet vers chaque enfant. En MLD : l'héritage est résolu en colonnes FK,
    // mais on affiche une note de contrainte (comme le « Partition » de
    // l'original) à la position du triangle.
    for h in &etat.doc.heritages {
        let Some(g) = triangle_heritage(&etat.doc, h, vt, vr, etat.formalisme) else { continue };
        if mld {
            // Note de contrainte MLD : petit label avec fond jaune pâle,
            // comme la note « Partition » de l'original, avec des lignes
            // pointillées vers chaque entité enfant (comme l'original).
            let texte = match h.contrainte {
                crate::domain::model::ContrainteHeritage::Aucune => "",
                crate::domain::model::ContrainteHeritage::Exclusion => "Exclusion",
                crate::domain::model::ContrainteHeritage::Totalite => "Totalité",
                crate::domain::model::ContrainteHeritage::ExclusionTotale => "Partition",
            };
            if !texte.is_empty() {
                let pos = ve(g.ct);
                let police = egui::FontId::proportional(11.0 * zoom);
                let galley = ui.painter().layout_no_wrap(
                    texte.to_string(), police.clone(), pal.texte);
                let taille = galley.rect.size();
                let rect_note = Rect::from_center_size(pos, taille + egui::vec2(8.0, 4.0) * zoom);
                // Lignes pointillées de la note vers chaque enfant
                let stroke_pointille = Stroke::new(1.0 * zoom, pal.bord);
                for &enfant_id in &h.enfants {
                    let Some(enfant) = etat.doc.entite(enfant_id) else { continue };
                    let r_enfant = rect_mld(enfant);
                    let bord_enfant = ve(intersection_bord(
                        r_enfant.center(), g.ct, r_enfant));
                    // Ligne pointillée : petits segments
                    let depart = rect_note.center();
                    let dir = (bord_enfant - depart).normalized();
                    let longueur = (bord_enfant - depart).length();
                    let mut t = 0.0f32;
                    while t < longueur {
                        let p1 = depart + dir * t;
                        let p2 = depart + dir * (t + 4.0 * zoom).min(longueur);
                        ui.painter().line_segment([p1, p2], stroke_pointille);
                        t += 8.0 * zoom;
                    }
                }
                // Fond jaune pâle (note) + bordure
                ui.painter().rect_filled(rect_note, 2.0 * zoom,
                    egui::Color32::from_rgb(0xFF, 0xFF, 0xCC));
                ui.painter().rect_stroke(rect_note, 2.0 * zoom,
                    Stroke::new(1.0 * zoom, pal.bord));
                ui.painter().text(pos, egui::Align2::CENTER_CENTER,
                    texte, police, pal.texte);
            }
            continue;
        }
        let selectionne = etat.selection.contient(Cible::Heritage(h.id));
        let trait_h = if selectionne {
            Stroke::new(2.0 * zoom, pal.selection)
        } else {
            trait_(1.2)
        };
        if uml {
            // --- Rendu UML : généralisation (triangle ouvert pointant vers le parent) ---
            // traits des enfants vers la base du triangle
            for &enfant_id in &h.enfants {
                let Some(enfant) = etat.doc.entite(enfant_id) else { continue };
                let rdoc = rect_de(enfant, vt, vr);
                let bord_e = intersection_bord(rdoc.center(), g.base_centre, rdoc);
                ui.painter().line_segment([ve(bord_e), ve(g.base_centre)], trait_h);
            }
            // trait de la base du triangle vers le parent
            ui.painter().line_segment([ve(g.apex), ve(g.bord_p)], trait_h);
            // triangle OUVERT (non rempli) à la pointe côté parent
            let pts = vec![ve(g.apex), ve(g.base_g), ve(g.base_d), ve(g.apex)];
            ui.painter().add(Shape::line(pts, trait_h));
            // lettre de contrainte à côté du triangle
            let lettre = h.contrainte.affiche();
            if !lettre.is_empty() {
                ui.painter().text(ve(g.ct), egui::Align2::CENTER_CENTER, lettre,
                    egui::FontId::proportional(11.0 * zoom), pal.texte);
            }
        } else {
            // --- Rendu MCD : triangle jaune rempli ---
            // trait parent → base du triangle
            ui.painter().line_segment([ve(g.bord_p), ve(g.base_centre)], trait_h);
            // traits sommet → bord de chaque enfant
            for &enfant_id in &h.enfants {
                let Some(enfant) = etat.doc.entite(enfant_id) else { continue };
                let rdoc = rect_de(enfant, vt, vr);
                let bord_e = intersection_bord(rdoc.center(), g.apex, rdoc);
                ui.painter().line_segment([ve(g.apex), ve(bord_e)], trait_h);
            }
            // triangle rempli : couleur héritage du document (m_7b0, blob+0x444)
            // + ombre portée — REA 2026-12-27 : rea-render-entite-findings.md §4
            let pts = vec![ve(g.apex), ve(g.base_g), ve(g.base_d)];
            let decal = egui::vec2(decal_ombre * zoom, decal_ombre * zoom);
            let pts_ombre: Vec<Pos2> = pts.iter().map(|p| *p + decal).collect();
            ui.painter().add(Shape::convex_polygon(pts_ombre, coul_ombre, Stroke::NONE));
            ui.painter().add(Shape::convex_polygon(pts, coul_heritage, trait_h));
            // lettre de contrainte au centre du triangle
            let lettre = h.contrainte.affiche();
            if !lettre.is_empty() {
                ui.painter().text(ve(g.ct), egui::Align2::CENTER_CENTER, lettre,
                    egui::FontId::proportional(11.0 * zoom), pal.texte);
            }
        }
    }
}
