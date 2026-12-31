//! Tracés multi-clics : aperçu pendant la saisie et création de l'illustration.
//! Extrait de ui/canvas.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use egui::{Pos2, Rect, Shape, Stroke};
use crate::domain::model::{Illustration, Outil};
use super::geometrie::{dessine_pointe, polyligne_ellipse};

/// Aperçu pendant le tracé (coordonnées écran)
pub(crate) fn dessine_apercu(ui: &mut egui::Ui, outil: Outil, d: Pos2, c: Pos2, points: &[Pos2], pal: &crate::ui::theme::Palette, zoom: f32) {
    let bleu = Stroke::new(1.0_f32 * zoom, pal.selection);
    match outil {
        Outil::Ligne => { ui.painter().line_segment([d, c], bleu); }
        Outil::Fleche => {
            ui.painter().line_segment([d, c], bleu);
            dessine_pointe(ui.painter(), d, c, pal, zoom);
        }
        Outil::Rectangle => { ui.painter().rect_stroke(Rect::from_two_pos(d, c), 0.0, bleu); }
        Outil::Image => { ui.painter().rect_stroke(Rect::from_two_pos(d, c), 0.0, bleu); }
        Outil::Prof => { ui.painter().rect_stroke(Rect::from_two_pos(d, c), 0.0, bleu); }
        Outil::Regle => { ui.painter().rect_stroke(Rect::from_two_pos(d, c), 0.0, bleu); }
        Outil::Texte => { ui.painter().rect_stroke(Rect::from_two_pos(d, c), 0.0, bleu); }
        Outil::Ellipse => { ui.painter().add(Shape::line(polyligne_ellipse(Rect::from_two_pos(d, c)), bleu)); }
        Outil::Crayon => {
            let mut pts: Vec<Pos2> = points.to_vec();
            pts.insert(0, d);
            ui.painter().add(Shape::line(pts, bleu));
        }
        _ => {}
    }
}

/// Ajoute un sommet au tracé multi-clics en cours (ignore les doublons :
/// deux clics au même endroit, à 3 pixels écran près, n'ajoutent qu'un sommet).
pub(crate) fn ajouter_sommet_trace(etat: &mut crate::app::Etat, c: Pos2, zoom: f32) {
    let doublon = etat.trace_points.last().map(|l| {
        let (dx, dy) = (l[0] - c.x, l[1] - c.y);
        (dx * dx + dy * dy).sqrt() * zoom < 3.0
    }).unwrap_or(false);
    if !doublon {
        etat.trace_points.push([c.x, c.y]);
    }
}

/// Termine un tracé multi-clics Ligne/Flèche : crée l'illustration à partir
/// des sommets accumulés (au moins 2) puis réinitialise l'état du tracé.
pub(crate) fn terminer_trace_ligne(etat: &mut crate::app::Etat, modifie: &mut bool) {
    if etat.trace_points.len() >= 2 {
        let id = etat.doc.next_id();
        let points = etat.trace_points.clone();
        let ill = match etat.outil {
            Outil::Ligne => Some(Illustration::Ligne { id, points, textes_attaches: Vec::new() }),
            Outil::Fleche => Some(Illustration::Fleche { id, points, textes_attaches: Vec::new() }),
            _ => None,
        };
        if let Some(i) = ill {
            etat.doc.illustrations.push(i);
            *modifie = true;
        }
    }
    etat.trace_clic_en_cours = false;
    etat.trace_depart = None;
    etat.trace_points.clear();
}
