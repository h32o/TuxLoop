//! Passes de peinture du canvas. Le contexte est Copy et limité à une portée
//! qui se termine avant les interactions mutables de la souris.
//! Extrait de ui/canvas/rendu.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use egui::{Pos2, Rect, Shape, Stroke, Vec2};
use crate::domain::model::{courbe_lisse, Boite, Cible, Illustration, Outil};
use super::super::geometrie::*;
use super::super::textures::*;

#[derive(Clone, Copy)]
pub(crate) struct ContextePeinture<'a> {
    pub(crate) ui: &'a egui::Ui,
    pub(crate) etat: &'a crate::app::Etat,
    pub(crate) pal: &'a crate::ui::theme::Palette,
    pub(crate) zoom: f32,
    pub(crate) origine: Pos2,
    pub(crate) rect_canvas: Rect,
    pub(crate) vt: bool,
    pub(crate) vr: bool,
    pub(crate) uml: bool,
    pub(crate) mld: bool,
    pub(crate) fond_uml: egui::Color32,
    pub(crate) fond_mld: egui::Color32,
    pub(crate) bleu_fk: egui::Color32,
    pub(crate) coul_heritage: egui::Color32,
    pub(crate) coul_ombre: egui::Color32,
    pub(crate) decal_ombre: f32,
    pub(crate) tables_mld: &'a std::collections::HashMap<String, crate::domain::iogen::TableMldVue>,
    pub(crate) ve: &'a dyn Fn(Pos2) -> Pos2,
    pub(crate) re: &'a dyn Fn(Rect) -> Rect,
    pub(crate) rec: &'a dyn Fn(Boite) -> Rect,
    pub(crate) trait_: &'a dyn Fn(f32) -> Stroke,
    pub(crate) rect_mld: &'a dyn Fn(&crate::domain::model::Entite) -> Rect,
}

pub(crate) fn dessine_fond_grille(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, origine, rect_canvas, .. } = ctx;
    // Fond blanc + grille en points (comme Looping), alignée sur l'origine : elle suit le panoramique
    ui.painter().rect_filled(rect_canvas, 0.0, pal.fond_feuille);
    if etat.grille_visible {
        let pas = (etat.doc.grille as f32 * 3.0 * zoom).max(3.0);
        let mut x = origine.x + ((rect_canvas.left() - origine.x) / pas).floor() * pas;
        while x <= rect_canvas.right() {
            let mut y = origine.y + ((rect_canvas.top() - origine.y) / pas).floor() * pas;
            while y <= rect_canvas.bottom() {
                ui.painter().circle_filled(Pos2::new(x, y), 1.0, etat.grille_couleur);
                y += pas;
            }
            x += pas;
        }
    }
}

mod illustrations;
mod heritages;
mod liens;
mod entites;
mod uml;
mod associations;
mod poignees;

pub(crate) use illustrations::dessine_illustrations;
pub(crate) use heritages::dessine_heritages;
pub(crate) use liens::dessine_liens;
pub(crate) use entites::{dessine_entites, dessine_fleches_fk_mld};
pub(crate) use associations::dessine_associations_mcd;
pub(crate) use poignees::{dessine_poignees_cassure, dessine_poignees_redimensionnement};
