//! Peinture des poignées de cassure et de redimensionnement.
use super::*;

pub(crate) fn dessine_poignees_cassure(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, ve, .. } = ctx;
    // --- Poignées des points de cassure ---
    // Visibles quand l'outil Cassure est actif, ou quand un lien avec des
    // points est sélectionné.
    if etat.outil == Outil::Cassure || etat.selection.cibles().iter().any(|c| matches!(c, Cible::Lien(_))) {
        for l in &etat.doc.liens {
            if l.points.is_empty() { continue; }
            let lien_selectionne = etat.selection.contient(Cible::Lien(l.id));
            if etat.outil != Outil::Cassure && !lien_selectionne { continue; }
            for pt in &l.points {
                let centre = ve(Pos2::new(pt[0], pt[1]));
                let t = 8.0 * zoom;
                let r = Rect::from_center_size(centre, Vec2::splat(t));
                ui.painter().rect_filled(r, 1.0, pal.fond_objet);
                ui.painter().rect_stroke(r, 1.0, Stroke::new(1.5 * zoom, pal.selection));
            }
        }
    }
}
pub(crate) fn dessine_poignees_redimensionnement(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, vt, vr, rec, .. } = ctx;
    // --- Poignées de redimensionnement (sélection unaire d'une entité) ---
    if etat.outil == Outil::Selection {
        if let Some(c) = etat.selection.unaire() {
            if matches!(c, Cible::Entite(_)) {
                if let Some(b) = etat.doc.boite_cible(c, vt, vr, etat.formalisme) {
                    let r = rec(b);
                    let t = 7.0; // côté des poignées, en pixels écran
                    for hx in [r.left(), r.right()] {
                        let pr = Rect::from_center_size(Pos2::new(hx, r.center().y), Vec2::splat(t));
                        ui.painter().rect_filled(pr, 1.5, pal.fond_objet);
                        ui.painter().rect_stroke(pr, 1.5, Stroke::new(1.5, pal.selection));
                    }
                }
            }
        }
    }
}
