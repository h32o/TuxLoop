//! Peinture des associations MCD, ombres et corps simplifié.
use super::*;

pub(crate) fn dessine_associations_mcd(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, uml, mld, decal_ombre, coul_ombre, re, trait_, .. } = ctx;
    // --- Associations en MCD : RoundRect cyan (capsule) avec ombre portée ;
    // cercle de rayon `marge` en mode « Asso simplifiée » (branche slot137).
    // En UML, pas de corps (le nom est porté par le lien, voir plus bas —
    // dispatch slot11 de l'original) ; en MLD, masquées (colonnes FK) ---
    // REA 2026-12-27 : scratchpad/rea-render-relation-findings.md.
    if !uml && !mld {
        // Passe ombre d'abord (l'original appelle Draw deux fois : arg4≠0 =
        // ombre décalée de m_8+1, remplissage gris, pas de bord).
        for a in &etat.doc.associations {
            let r_doc = rect_de_assoc(a);
            let r_ombre = re(Rect::from_min_size(
                r_doc.min + egui::vec2(decal_ombre, decal_ombre), r_doc.size()));
            let pts = forme_assoc(r_ombre, a, etat.doc.mode_mcd, etat.doc.arrondi_asso, zoom);
            ui.painter().add(Shape::convex_polygon(pts, coul_ombre, Stroke::NONE));
        }
        for a in &etat.doc.associations {
            let r = re(rect_de_assoc(a));
            let bord = if etat.selection.contient(Cible::Association(a.id)) {
                Stroke::new(1.5_f32 * zoom, pal.selection)
            } else {
                trait_(1.5)
            };
            let pts = forme_assoc(r, a, etat.doc.mode_mcd, etat.doc.arrondi_asso, zoom);
            ui.painter().add(Shape::convex_polygon(pts, pal.fond_assoc, bord));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, &a.nom,
                egui::FontId::proportional(12.0 * zoom), pal.texte);
        }
    }
}
