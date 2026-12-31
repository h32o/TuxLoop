//! Ciblage souris : objets sous le pointeur, points de cassure et magnétisme.
//! Extrait de ui/canvas.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use egui::Pos2;
use crate::domain::model::{courbe_lisse, Cible, Document, Formalisme, Illustration};
use super::geometrie::*;

pub(crate) fn entite_sous(p: Pos2, doc: &Document, voir_types: bool, voir_rubriques: bool) -> Option<u32> {
    doc.entites.iter().rev().find(|e| rect_de(e, voir_types, voir_rubriques).contains(p)).map(|e| e.id)
}

pub(crate) fn association_sous(p: Pos2, doc: &Document) -> Option<u32> {
    doc.associations.iter().rev()
        .find(|a| dans_assoc(p, rect_de_assoc(a), a, doc.mode_mcd, doc.arrondi_asso, 4.0))
        .map(|a| a.id)
}

/// L'illustration est-elle sous le point ? (boîte pour textes/rectangles/ellipses,
/// proximité du tracé pour lignes/flèches/crayons)
pub(crate) fn illustration_sous(i: &Illustration, p: Pos2) -> bool {
    match i {
        Illustration::Texte { .. } | Illustration::Rectangle { .. } | Illustration::Ellipse { .. }
        | Illustration::Image { .. } | Illustration::Prof { .. } | Illustration::Regle { .. }
        | Illustration::Titre { .. } => {
            let b = i.boite();
            p.x >= b.x - 4.0 && p.x <= b.x + b.l + 4.0 && p.y >= b.y - 4.0 && p.y <= b.y + b.h + 4.0
        }
        Illustration::Contrainte { x, y, .. }
        | Illustration::Cif { x, y, .. } => {
            // marqueur ponctuel : cercle de rayon ~12 px autour de (x,y)
            (p.x - *x).powi(2) + (p.y - *y).powi(2) <= 16.0_f32.powi(2)
        }
        Illustration::Ligne { points, .. } | Illustration::Fleche { points, .. } => {
            // le rendu est une courbe lissée : on teste la distance à la courbe
            // aplatie (pas aux cordes droites entre sommets)
            let lisse = courbe_lisse(points, 8);
            lisse.windows(2).any(|w| {
                distance_point_segment(p, Pos2::new(w[0][0], w[0][1]), Pos2::new(w[1][0], w[1][1])) < 6.0
            }) || points
                .first()
                .map(|p0| (p - Pos2::new(p0[0], p0[1])).length() < 6.0)
                .unwrap_or(false)
        }
        Illustration::Crayon { points, .. } => {
            points.windows(2).any(|w| {
                distance_point_segment(p, Pos2::new(w[0][0], w[0][1]), Pos2::new(w[1][0], w[1][1])) < 6.0
            }) || points
                .first()
                .map(|p0| (p - Pos2::new(p0[0], p0[1])).length() < 6.0)
                .unwrap_or(false)
        }
    }
}

/// Objet le plus haut sous le point (priorité inverse de l'ordre de dessin) :
/// entités puis associations, puis liens, héritages, illustrations.
/// Trouve un point de cassure près de la position `p` (coords document).
/// Renvoie (id_lien, index_dans_points) si un point est à moins de `rayon` px.
pub(crate) fn cassure_sous(p: Pos2, doc: &Document, rayon: f32) -> Option<(u32, usize)> {
    for l in doc.liens.iter().rev() {
        for (i, pt) in l.points.iter().enumerate() {
            let dx = p.x - pt[0];
            let dy = p.y - pt[1];
            if (dx * dx + dy * dy).sqrt() < rayon {
                return Some((l.id, i));
            }
        }
    }
    None
}

pub(crate) fn cible_sous(p: Pos2, doc: &Document, voir_types: bool, voir_rubriques: bool, formalisme: Formalisme, voir_illustrations: bool) -> Option<Cible> {
    for e in doc.entites.iter().rev() {
        if rect_de(e, voir_types, voir_rubriques).contains(p) {
            return Some(Cible::Entite(e.id));
        }
    }
    for a in doc.associations.iter().rev() {
        if dans_assoc(p, rect_de_assoc(a), a, doc.mode_mcd, doc.arrondi_asso, 4.0) {
            return Some(Cible::Association(a.id));
        }
    }
    // les liens : clic près du segment (ou de la polyligne si cassures)
    for l in doc.liens.iter().rev() {
        if let (Some(e), Some(a)) = (doc.entite(l.entite_id), doc.association(l.association_id)) {
            let ce = rect_de(e, voir_types, voir_rubriques).center();
            let ca = rect_de_assoc(a).center();
            let bord_e = intersection_bord(ce, ca, rect_de(e, voir_types, voir_rubriques));
            let bord_a = intersection_assoc(ca, ce, rect_de_assoc(a), a, doc.mode_mcd);
            if l.points.is_empty() {
                if distance_point_segment(p, bord_e, bord_a) < 8.0 {
                    return Some(Cible::Lien(l.id));
                }
            } else {
                // Polyligne : tester chaque segment.
                let mut prev = bord_e;
                for pt in &l.points {
                    let cur = Pos2::new(pt[0], pt[1]);
                    if distance_point_segment(p, prev, cur) < 8.0 {
                        return Some(Cible::Lien(l.id));
                    }
                    prev = cur;
                }
                if distance_point_segment(p, prev, bord_a) < 8.0 {
                    return Some(Cible::Lien(l.id));
                }
            }
        }
    }
    // Le rect persisté utilise son polygone ; le repli dynamique retrouve
    // exactement l'ancien disque de 16 unités autour de son centre.
    for h in doc.heritages.iter().rev() {
        if let Some(g) = triangle_heritage(doc, h, voir_types, voir_rubriques, formalisme) {
            if dans_heritage(&g, p, 8.0) {
                return Some(Cible::Heritage(h.id));
            }
        }
    }
    // les illustrations (dessinées sous les objets) — masquées si la case est décochée
    if voir_illustrations {
        for i in doc.illustrations.iter().rev() {
            if illustration_sous(i, p) {
                return Some(Cible::Illustration(i.id()));
            }
        }
    }
    None
}

/// Accroche un point document sur la grille si le magnétisme est actif.
pub(crate) fn aimante(etat: &crate::app::Etat, p: Pos2) -> Pos2 {
    if !etat.aimantation {
        return p;
    }
    let g = etat.doc.grille.max(1) as f32;
    Pos2::new((p.x / g).round() * g, (p.y / g).round() * g)
}
