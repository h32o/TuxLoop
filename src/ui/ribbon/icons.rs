//! Icônes du ruban dessinées au painter egui.
//! Extrait de ui/ribbon.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use egui::{Color32, FontId, Pos2};

// ---- icônes (dessinées, 24×24 autour du centre donné) ----

pub(crate) fn icone_selection(p: &egui::Painter, c: Pos2, col: Color32) {
    let pts = [
        c + egui::vec2(-6.0, -8.0), c + egui::vec2(-6.0, 6.0),
        c + egui::vec2(-1.0, 2.0), c + egui::vec2(2.0, 8.0),
        c + egui::vec2(4.0, 6.0), c + egui::vec2(1.0, 0.0),
        c + egui::vec2(6.0, -2.0),
    ];
    let points: Vec<Pos2> = pts.to_vec();
    p.add(egui::Shape::convex_polygon(points, col, egui::Stroke::NONE));
}

pub(crate) fn icone_entite(p: &egui::Painter, c: Pos2, col: Color32) {
    let r = egui::Rect::from_min_size(c + egui::vec2(-9.0, -8.0), egui::vec2(18.0, 16.0));
    p.rect_filled(r, 0.0, Color32::WHITE);
    p.rect_stroke(r, 0.0, egui::Stroke::new(1.0, col));
    p.line_segment([r.left_center(), r.right_center()], egui::Stroke::new(1.0, col));
}

pub(crate) fn icone_association(p: &egui::Painter, c: Pos2, col: Color32) {
    let r = egui::Rect::from_min_size(c + egui::vec2(-9.0, -6.0), egui::vec2(18.0, 12.0));
    p.rect_filled(r, 6.0, Color32::WHITE);
    p.rect_stroke(r, 6.0, egui::Stroke::new(1.0, col));
}

pub(crate) fn icone_heritage(p: &egui::Painter, c: Pos2, col: Color32) {
    // demi-cercle ouvert vers le haut (symbole Looping) + boîte enfant
    let centre = c + egui::vec2(0.0, 3.0);
    let rayon = 7.0;
    let pas = 16;
    let pts: Vec<Pos2> = (0..=pas)
        .map(|i| {
            let a = std::f32::consts::PI + (std::f32::consts::PI * i as f32 / pas as f32);
            Pos2::new(centre.x + rayon * a.cos(), centre.y - rayon * a.sin())
        })
        .collect();
    p.add(egui::Shape::line(pts, egui::Stroke::new(1.5, col)));
    p.line_segment([centre + egui::vec2(-7.0, 0.0), c + egui::vec2(-3.0, -7.0)],
        egui::Stroke::new(1.5, col));
    p.line_segment([centre + egui::vec2(7.0, 0.0), c + egui::vec2(3.0, -7.0)],
        egui::Stroke::new(1.5, col));
    let r = egui::Rect::from_min_size(c + egui::vec2(-4.0, -10.0), egui::vec2(8.0, 5.0));
    p.rect_stroke(r, 0.0, egui::Stroke::new(1.0, col));
}

pub(crate) fn icone_lien(p: &egui::Painter, c: Pos2, col: Color32) {
    p.line_segment([c + egui::vec2(-8.0, 6.0), c + egui::vec2(8.0, -6.0)],
        egui::Stroke::new(1.5, col));
    p.circle_filled(c + egui::vec2(-8.0, 6.0), 2.0, col);
    p.circle_filled(c + egui::vec2(8.0, -6.0), 2.0, col);
}

pub(crate) fn icone_texte(p: &egui::Painter, c: Pos2, col: Color32) {
    p.text(c, egui::Align2::CENTER_CENTER, "T",
        FontId::proportional(16.0), col);
}

pub(crate) fn icone_ligne(p: &egui::Painter, c: Pos2, col: Color32) {
    p.line_segment([c + egui::vec2(-8.0, 8.0), c + egui::vec2(8.0, -8.0)],
        egui::Stroke::new(1.5, col));
}

pub(crate) fn icone_fleche(p: &egui::Painter, c: Pos2, col: Color32) {
    let a = c + egui::vec2(-8.0, 8.0);
    let b = c + egui::vec2(8.0, -8.0);
    p.line_segment([a, b], egui::Stroke::new(1.5, col));
    p.line_segment([b, b + egui::vec2(-6.0, 1.0)], egui::Stroke::new(1.5, col));
    p.line_segment([b, b + egui::vec2(-1.0, 6.0)], egui::Stroke::new(1.5, col));
}

pub(crate) fn icone_rectangle(p: &egui::Painter, c: Pos2, col: Color32) {
    let r = egui::Rect::from_min_size(c + egui::vec2(-8.0, -6.0), egui::vec2(16.0, 12.0));
    p.rect_stroke(r, 0.0, egui::Stroke::new(1.5, col));
}

pub(crate) fn icone_ellipse(p: &egui::Painter, c: Pos2, col: Color32) {
    // ellipse approximée par une polyligne (egui 0.27 n'a pas de forme ellipse)
    let demi = egui::vec2(8.0, 5.0);
    let pas = 24;
    let pts: Vec<Pos2> = (0..=pas)
        .map(|i| {
            let a = 2.0 * std::f32::consts::PI * i as f32 / pas as f32;
            Pos2::new(c.x + demi.x * a.cos(), c.y + demi.y * a.sin())
        })
        .collect();
    p.add(egui::Shape::line(pts, egui::Stroke::new(1.5, col)));
}

pub(crate) fn icone_crayon(p: &egui::Painter, c: Pos2, col: Color32) {
    p.line_segment([c + egui::vec2(-6.0, 6.0), c + egui::vec2(4.0, -4.0)],
        egui::Stroke::new(2.5, col));
    p.line_segment([c + egui::vec2(4.0, -4.0), c + egui::vec2(7.0, -7.0)],
        egui::Stroke::new(1.5, col));
}

// ---- icônes des outils grisés (présents dans l'original, pas encore portés) ----

pub(crate) fn icone_prof(p: &egui::Painter, c: Pos2, col: Color32) {
    // personne : tête + épaules
    p.circle_stroke(c + egui::vec2(0.0, -4.0), 3.5, egui::Stroke::new(1.5, col));
    let pts: Vec<Pos2> = (0..=12)
        .map(|i| {
            let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 12.0;
            Pos2::new(c.x + 7.0 * a.cos(), c.y + 8.0 + 5.0 * a.sin())
        })
        .collect();
    p.add(egui::Shape::line(pts, egui::Stroke::new(1.5, col)));
}

pub(crate) fn icone_contrainte(p: &egui::Painter, c: Pos2, col: Color32) {
    // clé : anneau + tige + cran
    p.circle_stroke(c + egui::vec2(-4.0, -3.0), 3.5, egui::Stroke::new(1.5, col));
    p.line_segment([c + egui::vec2(-1.0, 0.0), c + egui::vec2(7.0, 7.0)], egui::Stroke::new(1.5, col));
    p.line_segment([c + egui::vec2(4.0, 4.0), c + egui::vec2(6.5, 1.5)], egui::Stroke::new(1.5, col));
}

pub(crate) fn icone_cif(p: &egui::Painter, c: Pos2, col: Color32) {
    // lien avec un anneau (contrainte d'unicité)
    p.line_segment([c + egui::vec2(-8.0, 6.0), c + egui::vec2(8.0, -6.0)], egui::Stroke::new(1.5, col));
    p.circle_stroke(c, 3.5, egui::Stroke::new(1.5, col));
}

pub(crate) fn icone_regle(p: &egui::Painter, c: Pos2, col: Color32) {
    // lien avec un point plein (règle de gestion)
    p.line_segment([c + egui::vec2(-8.0, 6.0), c + egui::vec2(8.0, -6.0)], egui::Stroke::new(1.5, col));
    p.circle_filled(c, 3.0, col);
}

pub(crate) fn icone_cassure(p: &egui::Painter, c: Pos2, col: Color32) {
    // ligne brisée en zigzag
    let pts = vec![
        c + egui::vec2(-8.0, 6.0),
        c + egui::vec2(-2.0, -2.0),
        c + egui::vec2(2.0, 2.0),
        c + egui::vec2(8.0, -6.0),
    ];
    p.add(egui::Shape::line(pts, egui::Stroke::new(1.5, col)));
}

pub(crate) fn icone_sous_modele(p: &egui::Painter, c: Pos2, col: Color32) {
    // rectangle en pointillés
    let r = egui::Rect::from_min_size(c + egui::vec2(-8.0, -6.0), egui::vec2(16.0, 12.0));
    for i in 0..4 {
        let x = r.left() + i as f32 * 4.0;
        p.line_segment([Pos2::new(x, r.top()), Pos2::new(x + 2.0, r.top())], egui::Stroke::new(1.2, col));
        p.line_segment([Pos2::new(x, r.bottom()), Pos2::new(x + 2.0, r.bottom())], egui::Stroke::new(1.2, col));
    }
    for i in 0..3 {
        let y = r.top() + i as f32 * 4.0;
        p.line_segment([Pos2::new(r.left(), y), Pos2::new(r.left(), y + 2.0)], egui::Stroke::new(1.2, col));
        p.line_segment([Pos2::new(r.right(), y), Pos2::new(r.right(), y + 2.0)], egui::Stroke::new(1.2, col));
    }
}

pub(crate) fn icone_image(p: &egui::Painter, c: Pos2, col: Color32) {
    // cadre avec soleil + montagne
    let r = egui::Rect::from_min_size(c + egui::vec2(-8.0, -6.0), egui::vec2(16.0, 12.0));
    p.rect_stroke(r, 0.0, egui::Stroke::new(1.5, col));
    p.circle_filled(c + egui::vec2(-4.0, -2.5), 1.5, col);
    let pts = vec![
        c + egui::vec2(-6.0, 5.0),
        c + egui::vec2(-1.0, -1.0),
        c + egui::vec2(3.0, 3.0),
        c + egui::vec2(6.0, 0.0),
        c + egui::vec2(6.0, 5.0),
    ];
    p.add(egui::Shape::line(pts, egui::Stroke::new(1.2, col)));
}

pub(crate) fn icone_vue(p: &egui::Painter, c: Pos2, col: Color32) {
    // fenêtre avec barre de titre
    let r = egui::Rect::from_min_size(c + egui::vec2(-8.0, -6.0), egui::vec2(16.0, 12.0));
    p.rect_stroke(r, 0.0, egui::Stroke::new(1.5, col));
    p.line_segment(
        [Pos2::new(r.left(), r.top() + 3.5), Pos2::new(r.right(), r.top() + 3.5)],
        egui::Stroke::new(1.2, col),
    );
}

pub(crate) fn icone_organiser(p: &egui::Painter, c: Pos2, col: Color32) {
    // grille de 4 petits rectangles
    for dx in [-4.5_f32, 1.5] {
        for dy in [-4.5_f32, 1.5] {
            let r = egui::Rect::from_min_size(c + egui::vec2(dx, dy), egui::vec2(3.5, 3.5));
            p.rect_stroke(r, 0.0, egui::Stroke::new(1.2, col));
        }
    }
}
