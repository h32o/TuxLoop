//! Peinture des liens et de leurs étiquettes différées.
use super::*;

pub(crate) fn dessine_liens(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, vt, vr, uml, mld, ve, trait_, .. } = ctx;
    // --- Liens (trait entité↔association) + UNE cardinalité par lien, côté
    // entité — comme l'original, qui n'affiche que l'extrémité entité (le label
    // côté association du fichier est un placeholder toujours 0,n, jamais affiché) ---
    // En UML : le nom de l'association est posé comme label sur le lien, et les
    // cardinalités utilisent la notation multiplicité (0..1, 1, *, 1..*).
    let mut etiquettes: Vec<(Pos2, String)> = Vec::new();
    for l in &etat.doc.liens {
        if mld { continue; } // en MLD, les associations sont remplacées par les FK
        if let (Some(e), Some(a)) = (etat.doc.entite(l.entite_id), etat.doc.association(l.association_id)) {
            let ce = rect_de(e, vt, vr).center();
            let ca = rect_de_assoc(a).center();
            let bord_e = ve(intersection_bord(ce, ca, rect_de(e, vt, vr)));
            let bord_a = ve(intersection_assoc(ca, ce, rect_de_assoc(a), a, etat.doc.mode_mcd));
            let sel_l = etat.selection.contient(Cible::Lien(l.id));
            let stroke = if sel_l {
                Stroke::new(2.0 * zoom, pal.selection)
            } else {
                trait_(1.2)
            };
            // Tracé : ligne droite, polyligne passant par les points de cassure,
            // ou courbe lissée si « Lissage cassure » est coché (champ 55 genre 1).
            if l.points.is_empty() {
                ui.painter().line_segment([bord_e, bord_a], stroke);
            } else {
                let mut pts: Vec<Pos2> = vec![bord_e];
                for p in &l.points {
                    pts.push(ve(Pos2::new(p[0], p[1])));
                }
                pts.push(bord_a);
                if l.lissage && pts.len() >= 3 {
                    // Courbe lissée (Catmull-Rom) passant par les points de cassure.
                    // Même fonction que les polylignes Tracé/Flèche de l'original.
                    let raw: Vec<[f32; 2]> = pts.iter().map(|p| [p.x, p.y]).collect();
                    let lisse = courbe_lisse(&raw, 16);
                    let smooth_pts: Vec<Pos2> = lisse.iter().map(|p| Pos2::new(p[0], p[1])).collect();
                    ui.painter().add(egui::Shape::line(smooth_pts, stroke));
                } else {
                    ui.painter().add(egui::Shape::line(pts, stroke));
                }
            }
            // une seule étiquette par lien : la cardinalité, posée près du bout ENTITÉ
            // En mode « Asso simplifiée » (mode_mcd==2), les cardinalités sont masquées
            // (REA 2026-12-27 : scratchpad/mode-scan-findings.md §5.3).
            let dir = (bord_a - bord_e).normalized();
            let pos_e = bord_e + dir * (26.0 * zoom);
            if etat.doc.mode_mcd != 2 {
                // Min/Max personnalisés remplacent l'affichage standard
                let card_str = if let (Some(mn), Some(mx)) = (l.card_min, l.card_max) {
                    let max_str = if mx >= 99 { "n".to_string() } else { mx.to_string() };
                    format!("{},{}", mn, max_str)
                } else if uml {
                    l.card_entite.affiche_uml().to_string()
                } else {
                    l.card_entite.affiche().to_string()
                };
                etiquettes.push((pos_e, card_str));
                // Libellé de rôle affiché sous la cardinalité si « Afficher » est coché
                if l.role_afficher && !l.role_libelle.is_empty() {
                    let pos_role = pos_e + dir * (18.0 * zoom);
                    etiquettes.push((pos_role, l.role_libelle.clone()));
                }
            }
            // En UML : nom de l'association comme label au milieu du lien
            if uml && !a.nom.is_empty() {
                let milieu = bord_e + (bord_a - bord_e) * 0.5;
                etiquettes.push((milieu, a.nom.clone()));
            }
        }
    }
    for (pos, card) in etiquettes {
        ui.painter().text(pos, egui::Align2::CENTER_CENTER, card,
            egui::FontId::proportional(12.0 * zoom), pal.texte);
    }
}
