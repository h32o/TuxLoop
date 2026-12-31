//! Géométrie du canvas : boîtes, triangles d'héritage, formes d'associations,
//! polylignes et intersections. Extrait de ui/canvas.rs le 2026-12-27.

use eframe::egui;
use egui::{Pos2, Rect, Stroke, Vec2};
use crate::domain::model::{Boite, Document, Formalisme};

pub(crate) fn rect_de(e: &crate::domain::model::Entite, voir_types: bool, voir_rubriques: bool) -> Rect {
    let b = e.boite(voir_types, voir_rubriques);
    Rect::from_min_size(Pos2::new(b.x, b.y), Vec2::new(b.l, b.h))
}

pub(crate) fn rect_de_assoc(a: &crate::domain::model::Association) -> Rect {
    let b = a.boite();
    Rect::from_min_size(Pos2::new(b.x, b.y), Vec2::new(b.l, b.h))
}

/// Intersection du rayon centre→extérieur avec l'ELLIPSE inscrite dans le rect.
/// Utilisée pour les liens vers les associations : le corps (RoundRect) est
/// dessiné par-dessus l'extrémité du lien, donc l'approximation ellipse reste
/// visuellement propre. REA 2026-12-27.
pub(crate) fn intersection_ellipse(centre: Pos2, exterieur: Pos2, rect: Rect) -> Pos2 {
    let d = exterieur - centre;
    let rx = (rect.width() / 2.0).max(1.0);
    let ry = (rect.height() / 2.0).max(1.0);
    let k = ((d.x / rx).powi(2) + (d.y / ry).powi(2)).sqrt();
    if k < 1e-6 {
        return centre;
    }
    centre + d / k
}

/// Géométrie du triangle d'héritage en coordonnées document (partagée entre
/// le rendu et le test de clic).
pub(crate) struct TriangleHeritage {
    pub(crate) apex: Pos2,
    pub(crate) base_g: Pos2,
    pub(crate) base_d: Pos2,
    pub(crate) base_centre: Pos2,
    pub(crate) ct: Pos2,
    pub(crate) bord_p: Pos2,
    /// Vrai seulement pour le rect1 persisté ; le repli conserve son ancien
    /// ciblage en disque, sans polygone ni marge.
    pub(crate) persiste: bool,
}

/// Triangle rect1 de la branche originale `m_3f4 == 0` (MCD et MLD) :
/// apex au milieu haut, base en bas. Le centre entier suit la division C++.
fn triangle_depuis_rect(
    doc: &Document,
    h: &crate::domain::model::Heritage,
    vt: bool,
    vr: bool,
    rect: [i32; 4],
) -> Option<TriangleHeritage> {
    let parent = doc.entite(h.parent_id)?;
    let rp = rect_de(parent, vt, vr);
    let cx = ((rect[0] as i64 + rect[2] as i64) / 2) as f32;
    let apex = Pos2::new(cx, rect[1] as f32);
    let base_g = Pos2::new(rect[0] as f32, rect[3] as f32);
    let base_d = Pos2::new(rect[2] as f32, rect[3] as f32);
    let base_centre = Pos2::new(cx, rect[3] as f32);
    let ct = Pos2::new(
        (rect[0] as f32 + rect[2] as f32) / 2.0,
        (rect[1] as f32 + rect[3] as f32) / 2.0,
    );
    let bord_p = intersection_bord(rp.center(), base_centre, rp);
    Some(TriangleHeritage { apex, base_g, base_d, base_centre, ct, bord_p, persiste: true })
}

/// Triangle d'héritage. MCD/MLD utilisent le rect1 frais persisté ; UML garde
/// le repli dynamique tant que le polygone rect2 n'est pas implémenté.
pub(crate) fn triangle_heritage(
    doc: &Document,
    h: &crate::domain::model::Heritage,
    vt: bool,
    vr: bool,
    formalisme: Formalisme,
) -> Option<TriangleHeritage> {
    if formalisme != Formalisme::Uml {
        if let Some(g) = doc.rectangles_heritage_frais(h) {
            if let Some(t) = triangle_depuis_rect(doc, h, vt, vr, g.rect) {
                return Some(t);
            }
        }
    }

    // Repli générique : triangle posé entre le parent et le centroïde des enfants.
    let parent = doc.entite(h.parent_id)?;
    let rp = rect_de(parent, vt, vr);
    let cp = rp.center();
    let mut somme = Vec2::ZERO;
    let mut n = 0u32;
    for &id in &h.enfants {
        if let Some(e) = doc.entite(id) {
            somme += rect_de(e, vt, vr).center().to_vec2();
            n += 1;
        }
    }
    if n == 0 {
        return None;
    }
    let cc = Pos2::new(somme.x / n as f32, somme.y / n as f32);
    let dir = (cc - cp).normalized();
    if dir == Vec2::ZERO {
        return None;
    }
    let bord_p = intersection_bord(cp, cc, rp);
    let ct = bord_p + (cc - bord_p) * 0.45;
    let perp = Vec2::new(-dir.y, dir.x);
    let (ht, wb) = (16.0_f32, 14.0_f32);
    let apex = ct + dir * ht;
    let base_centre = ct - dir * (ht * 0.55);
    Some(TriangleHeritage {
        apex,
        base_g: base_centre + perp * wb,
        base_d: base_centre - perp * wb,
        base_centre,
        ct,
        bord_p,
        persiste: false,
    })
}

/// Test de clic dans un triangle persisté non dégénéré ou près de ses côtés.
pub(crate) fn dans_triangle_heritage(g: &TriangleHeritage, p: Pos2, marge: f32) -> bool {
    if !p.x.is_finite() || !p.y.is_finite() {
        return false;
    }
    let ab = g.base_g - g.apex;
    let ac = g.base_d - g.apex;
    let aire_double = ab.x * ac.y - ab.y * ac.x;
    if !aire_double.is_finite() || aire_double.abs() <= f32::EPSILON {
        return false;
    }
    let signe = |a: Pos2, b: Pos2| {
        (p.x - b.x) * (a.y - b.y) - (a.x - b.x) * (p.y - b.y)
    };
    let d1 = signe(g.apex, g.base_g);
    let d2 = signe(g.base_g, g.base_d);
    let d3 = signe(g.base_d, g.apex);
    let negatif = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positif = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    if !(negatif && positif) {
        return true;
    }
    [
        (g.apex, g.base_g),
        (g.base_g, g.base_d),
        (g.base_d, g.apex),
    ]
    .into_iter()
    .any(|(a, b)| distance_point_segment(p, a, b) <= marge)
}

/// Ciblage partagé : polygone pour une géométrie persistée, ancien disque de
/// 16 unités pour le repli dynamique, sans marge supplémentaire.
pub(crate) fn dans_heritage(g: &TriangleHeritage, p: Pos2, marge: f32) -> bool {
    if g.persiste {
        dans_triangle_heritage(g, p, marge)
    } else {
        (p - g.ct).length() < 16.0
    }
}

/// Intersection d'un rectangle (coordonnées document) avec une boîte.
pub(crate) fn rects_intersectent(r: Rect, b: Boite) -> bool {
    r.min.x <= b.x + b.l && r.max.x >= b.x && r.min.y <= b.y + b.h && r.max.y >= b.y
}

/// Côte de la poignée de redimensionnement sous le pointeur (true = bord
/// gauche), dans le rect ÉCRAN de la boîte ; None hors des poignées.
pub(crate) fn poignee_dans_rect(r: Rect, pc: Pos2) -> Option<bool> {
    let m = 5.0; // demi-épaisseur de la zone cliquable, en pixels écran
    if pc.y < r.top() - m || pc.y > r.bottom() + m {
        return None;
    }
    if (pc.x - r.left()).abs() <= m {
        Some(true)
    } else if (pc.x - r.right()).abs() <= m {
        Some(false)
    } else {
        None
    }
}

/// Pointe de flèche en b (coordonnées écran) : les barbes partent de la pointe
/// vers l'ARRIÈRE (direction a→b + π, écart ±0,45 rad) — une pointe dont les
/// barbes splayeraient vers l'avant serait inversée.
pub(crate) fn dessine_pointe(p: &egui::Painter, a: Pos2, b: Pos2, pal: &crate::ui::theme::Palette, zoom: f32) {
    let angle = (b.y - a.y).atan2(b.x - a.x);
    for ecart in [0.45_f32, -0.45] {
        let dir = angle + std::f32::consts::PI + ecart;
        let pt = Pos2::new(b.x + 12.0 * zoom * dir.cos(), b.y + 12.0 * zoom * dir.sin());
        p.line_segment([b, pt], Stroke::new(1.0_f32 * zoom, pal.bord));
    }
}

/// Ellipse approximée par une polyligne (egui 0.27 n'a pas de forme ellipse)
pub(crate) fn polyligne_ellipse(r: Rect) -> Vec<Pos2> {
    let centre = r.center();
    let demi = r.size() / 2.0;
    let pas = 32;
    (0..=pas)
        .map(|i| {
            let a = 2.0 * std::f32::consts::PI * i as f32 / pas as f32;
            Pos2::new(centre.x + demi.x * a.cos(), centre.y + demi.y * a.sin())
        })
        .collect()
}

/// RoundRect aux coins elliptiques, fidèle au RoundRect GDI de l'original :
/// rayons de coin bornés par les demi-dimensions du rect ; quand ils les
/// atteignent, la forme dégénère en ellipse (capsule pour les rects larges).
/// REA 2026-12-27 : scratchpad/rea-render-relation-findings.md (rayons
/// doc->m_534 × doc->m_538 = 60×60).
pub(crate) fn polyligne_roundrect(r: Rect, rayon_x: f32, rayon_y: f32) -> Vec<Pos2> {
    let rx = rayon_x.max(0.0).min(r.width() / 2.0);
    let ry = rayon_y.max(0.0).min(r.height() / 2.0);
    if rx <= 0.01 || ry <= 0.01 {
        return vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    }
    let c = r.center();
    let cx_d = r.width() / 2.0 - rx; // demi-longueur du segment central horizontal
    let cy_d = r.height() / 2.0 - ry;
    let pas = 8; // segments par quart d'ellipse
    // (centre du coin, angle début, angle fin) — sens horaire écran (y vers le bas)
    let coins = [
        (c.x + cx_d, c.y - cy_d, -std::f32::consts::FRAC_PI_2, 0.0),                 // haut-droit
        (c.x + cx_d, c.y + cy_d, 0.0, std::f32::consts::FRAC_PI_2),                  // bas-droit
        (c.x - cx_d, c.y + cy_d, std::f32::consts::FRAC_PI_2, std::f32::consts::PI), // bas-gauche
        (c.x - cx_d, c.y - cy_d, std::f32::consts::PI, 3.0 * std::f32::consts::FRAC_PI_2), // haut-gauche
    ];
    let mut pts = Vec::with_capacity(4 * (pas + 1));
    for (ccx, ccy, a0, a1) in coins {
        for i in 0..=pas {
            let a = a0 + (a1 - a0) * i as f32 / pas as f32;
            pts.push(Pos2::new(ccx + rx * a.cos(), ccy + ry * a.sin()));
        }
    }
    pts
}

/// Corps d'une association éligible au rendu simplifié (branche slot137 de
/// l'original) : mode « Asso simplifiée » (mode_mcd==2), sans attributs,
 /// flag_rendu==0. REA 2026-12-27 : rea-render-relation / rea-mode-rendering.
pub(crate) fn assoc_simplifiee(a: &crate::domain::model::Association, mode_mcd: i32) -> bool {
    mode_mcd == 2 && a.rubriques.is_empty() && a.flag_rendu == 0 && a.marge > 0
}

/// Polygone du corps d'une association à l'écran : cercle de rayon `marge`
/// (m_39c) autour du centre en mode simplifié (branche Ellipse du Draw
/// original), sinon RoundRect aux coins `arrondi` (branche RoundRect).
pub(crate) fn forme_assoc(r: Rect, a: &crate::domain::model::Association, mode_mcd: i32,
               arrondi: [i32; 2], zoom: f32) -> Vec<Pos2> {
    if assoc_simplifiee(a, mode_mcd) {
        let rayon = a.marge as f32 * zoom;
        return polyligne_ellipse(Rect::from_center_size(r.center(), Vec2::splat(2.0 * rayon)));
    }
    polyligne_roundrect(r, arrondi[0] as f32 * zoom, arrondi[1] as f32 * zoom)
}

/// Point d'attache d'un lien sur le bord du corps d'une association (coordonnées
/// document) : sur le cercle simplifié si applicable, sinon sur l'ellipse
/// inscrite (approximation du RoundRect — le corps est dessinée par-dessus le
/// lien, l'extrémité reste masquée proprement).
pub(crate) fn intersection_assoc(centre: Pos2, exterieur: Pos2, r: Rect,
                      a: &crate::domain::model::Association, mode_mcd: i32) -> Pos2 {
    if assoc_simplifiee(a, mode_mcd) {
        let d = exterieur - centre;
        let len = d.length();
        if len < 1e-6 {
            return centre;
        }
        return centre + d * (a.marge as f32 / len);
    }
    intersection_ellipse(centre, exterieur, r)
}

/// Test de clic dans le corps d'une association : cercle simplifié ou
/// RoundRect aux coins elliptiques (test exact), marge en unités document.
pub(crate) fn dans_assoc(p: Pos2, r: Rect, a: &crate::domain::model::Association,
              mode_mcd: i32, arrondi: [i32; 2], marge: f32) -> bool {
    let c = r.center();
    if assoc_simplifiee(a, mode_mcd) {
        return (p - c).length() <= a.marge as f32 + marge;
    }
    let rx = (arrondi[0] as f32).min(r.width() / 2.0).max(0.01);
    let ry = (arrondi[1] as f32).min(r.height() / 2.0).max(0.01);
    let hx = r.width() / 2.0 + marge;
    let hy = r.height() / 2.0 + marge;
    let dx = (p.x - c.x).abs();
    let dy = (p.y - c.y).abs();
    if dx > hx || dy > hy {
        return false;
    }
    let qx = dx - (hx - rx);
    let qy = dy - (hy - ry);
    if qx <= 0.0 || qy <= 0.0 {
        return true; // zone centrale ou bords droits
    }
    (qx / rx).powi(2) + (qy / ry).powi(2) <= 1.0
}

/// Distance d'un point au segment [a, b]
pub(crate) fn distance_point_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    if ab == Vec2::ZERO { return (p - a).length(); }
    let t = ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
    let projete = a + ab * t;
    (p - projete).length()
}

/// Intersection du rayon centre→extérieur avec le bord du rectangle
pub(crate) fn intersection_bord(centre: Pos2, exterieur: Pos2, rect: Rect) -> Pos2 {
    let dir = exterieur - centre;
    if dir == Vec2::ZERO { return centre; }
    let mut t = f32::INFINITY;
    if dir.x != 0.0 {
        let t1 = (rect.left() - centre.x) / dir.x;
        let t2 = (rect.right() - centre.x) / dir.x;
        for tt in [t1, t2] { if tt > 0.0 { t = t.min(tt); } }
    }
    if dir.y != 0.0 {
        let t3 = (rect.top() - centre.y) / dir.y;
        let t4 = (rect.bottom() - centre.y) / dir.y;
        for tt in [t3, t4] { if tt > 0.0 { t = t.min(tt); } }
    }
    if !t.is_finite() { return centre; }
    centre + dir * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document_mcd_ctf() -> Document {
        let chemin = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/loo samples/MCD_CTF_original.loo");
        let octets = std::fs::read(chemin).expect("lecture MCD_CTF");
        crate::infra::loo::parse(&octets).expect("parse MCD_CTF").document
    }

    #[test]
    fn rect1_pilote_mcd_et_mld_pas_le_repli_uml() {
        let doc = document_mcd_ctf();
        let h = &doc.heritages[0];
        let mcd = triangle_heritage(&doc, h, false, false, Formalisme::Mcd).unwrap();
        assert_eq!(mcd.apex, Pos2::new(1640.0, 470.0));
        assert_eq!(mcd.base_g, Pos2::new(1610.0, 500.0));
        assert_eq!(mcd.base_d, Pos2::new(1670.0, 500.0));

        let mld = triangle_heritage(&doc, h, false, false, Formalisme::Mld).unwrap();
        assert_eq!(
            (mld.apex, mld.base_g, mld.base_d, mld.base_centre, mld.ct),
            (mcd.apex, mcd.base_g, mcd.base_d, mcd.base_centre, mcd.ct)
        );
        let uml = triangle_heritage(&doc, h, false, false, Formalisme::Uml).unwrap();
        assert_ne!(
            (uml.apex, uml.base_g, uml.base_d),
            (mcd.apex, mcd.base_g, mcd.base_d)
        );
        assert!(mcd.persiste);
        assert!(!uml.persiste);

        assert!(dans_triangle_heritage(&mcd, mcd.ct, 0.0));
        assert!(dans_triangle_heritage(&mcd, mcd.apex, 0.0));
        assert!(dans_triangle_heritage(&mcd, Pos2::new(1608.0, 500.0), 3.0));
        assert!(!dans_triangle_heritage(&mcd, Pos2::new(-1000.0, -1000.0), 0.0));
    }

    fn triangle_degenere(persiste: bool) -> TriangleHeritage {
        let ct = Pos2::new(10.0, 10.0);
        TriangleHeritage {
            apex: ct,
            base_g: ct,
            base_d: ct,
            base_centre: ct,
            ct,
            bord_p: ct,
            persiste,
        }
    }

    #[test]
    fn ciblage_generique_en_disque_et_polygone_degenere_refuse() {
        let generique = triangle_degenere(false);
        assert!(dans_heritage(&generique, Pos2::new(25.9, 10.0), 8.0));
        assert!(!dans_heritage(&generique, Pos2::new(26.0, 10.0), 8.0));
        assert!(dans_heritage(&generique, generique.ct, 8.0));

        let persiste = triangle_degenere(true);
        assert!(!dans_heritage(&persiste, persiste.ct, 8.0));
        assert!(!dans_heritage(&persiste, Pos2::new(-1000.0, -1000.0), 8.0));

        let colineaire = TriangleHeritage {
            apex: Pos2::new(0.0, 0.0),
            base_g: Pos2::new(1.0, 1.0),
            base_d: Pos2::new(2.0, 2.0),
            ..persiste
        };
        assert!(!dans_heritage(&colineaire, Pos2::new(1.0, 1.0), 8.0));
    }
}
