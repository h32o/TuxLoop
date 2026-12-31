//! Interactions souris du canvas : tracé, clics et glisser-sélection.
//! `modifie` est passé par valeur puis retourné pour préserver les
//! indicateurs de modification sans changer les corps extraits.

use crate::app::ModeGlisser;
use crate::domain::model::{courbe_lisse, Boite, Cible, Illustration, Outil, Selection};
use eframe::egui;
use egui::{Pos2, Rect, Shape, Stroke, Vec2};
use super::super::ciblage::*;
use super::super::geometrie::*;
use super::super::trace::*;

pub(crate) struct ContexteTrace<'a> {
    pub(crate) ui: &'a mut egui::Ui,
    pub(crate) etat: &'a mut crate::app::Etat,
    pub(crate) reponse: &'a egui::Response,
    pub(crate) rect_canvas: Rect,
    pub(crate) pos_doc: Option<Pos2>,
    pub(crate) espace: bool,
    pub(crate) zoom: f32,
    pub(crate) pal: &'a crate::ui::theme::Palette,
    pub(crate) ve: &'a dyn Fn(Pos2) -> Pos2,
    pub(crate) vd: &'a dyn Fn(Pos2) -> Pos2,
    pub(crate) modifie: bool,
}

pub(crate) struct ContexteClics<'a> {
    pub(crate) etat: &'a mut crate::app::Etat,
    pub(crate) reponse: &'a egui::Response,
    pub(crate) pos_doc: Option<Pos2>,
    pub(crate) pos_doc_aim: Option<Pos2>,
    pub(crate) espace: bool,
    pub(crate) mods: &'a egui::Modifiers,
    pub(crate) zoom: f32,
    pub(crate) vt: bool,
    pub(crate) vr: bool,
    pub(crate) modifie: bool,
}

pub(crate) struct ContexteGlisser<'a> {
    pub(crate) ui: &'a mut egui::Ui,
    pub(crate) etat: &'a mut crate::app::Etat,
    pub(crate) reponse: &'a egui::Response,
    pub(crate) pos_clic: Option<Pos2>,
    pub(crate) pos_doc: Option<Pos2>,
    pub(crate) espace: bool,
    pub(crate) mods: &'a egui::Modifiers,
    pub(crate) zoom: f32,
    pub(crate) vt: bool,
    pub(crate) vr: bool,
    pub(crate) pal: &'a crate::ui::theme::Palette,
    pub(crate) ve: &'a dyn Fn(Pos2) -> Pos2,
    pub(crate) rec: &'a dyn Fn(Boite) -> Rect,
    pub(crate) modifie: bool,
}

mod trace;
mod clics;
mod glisser;

pub(crate) use trace::gere_trace;
pub(crate) use clics::gere_clics;
pub(crate) use glisser::gere_glisser;
