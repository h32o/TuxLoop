//! Widgets réutilisables du ruban : panneaux, titres, séparateurs et boutons.
//! Extrait de ui/ribbon.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::Outil;
use eframe::egui;
use egui::{Color32, FontId, Pos2, Vec2};
use super::{ACCENT, BOUTON_ACTIF, BOUTON_SURVOL};

/// Un panneau du ruban : contenu dans une frame. Le titre n'est PAS peint ici :
/// il est enregistré dans `titres` (titre, couleur, centre_x) pour être peint
/// par bande_titres sous la ligne. Le peindre ici le ferait déborder du rect
/// alloué : dans une disposition horizontale, add_space n'ajoute que de la
/// LARGEUR, pas de la hauteur (Frame::show hérite du layout parent).
pub(crate) fn panneau(
    ui: &mut egui::Ui,
    titre: &str,
    titre_couleur: Color32,
    titres: &mut Vec<(String, Color32, f32)>,
    contenu: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::none().inner_margin(egui::Margin::symmetric(3.0, 4.0)).show(ui, |ui| {
        contenu(ui);
        titres.push((titre.to_string(), titre_couleur, ui.min_rect().center().x));
    });
}

/// Bande de titres sous une ligne de panneaux : chaque titre est centré sous
/// son panneau. Allouée dans la disposition verticale parente, donc position
/// déterministe, sans chevauchement avec la ligne suivante.
pub(crate) fn bande_titres(ui: &mut egui::Ui, titres: &[(String, Color32, f32)]) {
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 14.0),
        egui::Sense::hover(),
    );
    for (titre, couleur, centre_x) in titres {
        ui.painter().text(
            Pos2::new(*centre_x, rect.center().y),
            egui::Align2::CENTER_CENTER, titre,
            FontId::proportional(10.0), *couleur,
        );
    }
}

/// Séparateur vertical entre les panneaux
pub(crate) fn sep(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(2.0, 92.0), egui::Sense::hover());    let x = rect.center().x;
    ui.painter().line_segment(
        [Pos2::new(x, rect.top() + 4.0), Pos2::new(x, rect.bottom() - 4.0)],
        egui::Stroke::new(1.0, Color32::from_gray(190)),
    );
}

/// Petit bouton carré avec un triangle descendant dessiné au painter, qui
/// bascule l'ouverture du popup `popup_id`. Le glyphe « ▼ » est absent de la
/// police embarquée (rend tofu), d'où le dessin manuel — même approche que
/// les icônes du ruban. Utilisé pour les dropdowns de mode MCD/UML.
pub(crate) fn bouton_triangle_bas(ui: &mut egui::Ui, popup_id: egui::Id, survol: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), egui::Sense::click());
    if response.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    }
    let ouvert = ui.memory(|mem| mem.is_popup_open(popup_id));
    let visuals = ui.style().interact(&response);
    if response.hovered() || ouvert {
        ui.painter().rect_filled(rect, 2.0, visuals.bg_fill);
    }
    ui.painter().rect_stroke(rect, 2.0, visuals.bg_stroke);
    let c = rect.center();
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 4.5, c.y - 2.5),
            Pos2::new(c.x + 4.5, c.y - 2.5),
            Pos2::new(c.x, c.y + 3.5),
        ],
        visuals.text_color(),
        egui::Stroke::NONE,
    ));
    response.on_hover_text(survol)
}

/// Bouton d'outil : zone cliquable avec icône dessinée + libellé peint en dessous
pub(crate) fn bouton_outil(
    ui: &mut egui::Ui,
    etat: &crate::app::Etat,
    icone: fn(&egui::Painter, Pos2, Color32),
    label: &str,
    outil: Outil,
) -> bool {
    // largeur adaptée au libellé (peint sous l'icône) : sinon les libellés
    // longs ("Association", "Rectangle") débordent sur le bouton voisin,
    // car les peindres ne réservent pas de place dans la disposition.
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        FontId::proportional(10.0),
        crate::ui::theme::palette(etat.sombre).texte,
    );
    let taille = Vec2::new(galley.rect.width().max(38.0) + 6.0, 46.0);
    let (rect, reponse) = ui.allocate_exact_size(taille, egui::Sense::click());
    let actif = etat.outil == outil;
    let survol = reponse.hovered();
    if actif || survol {
        let fill = if actif { BOUTON_ACTIF } else { BOUTON_SURVOL };
        ui.painter().rect_filled(rect, 3.0, fill);
    }
    icone(ui.painter(), rect.center() + egui::vec2(0.0, -7.0), ACCENT);
    ui.painter().text(
        rect.center() + egui::vec2(0.0, 13.0),
        egui::Align2::CENTER_CENTER, label,
        FontId::proportional(10.0), crate::ui::theme::palette(etat.sombre).texte,
    );
    reponse.clicked()
}

/// Bouton d'outil grisé : présent dans l'original mais pas encore implémenté
/// dans le port. Non cliquable, avec infobulle explicative.
pub(crate) fn bouton_outil_grise(
    ui: &mut egui::Ui,
    etat: &crate::app::Etat,
    icone: fn(&egui::Painter, Pos2, Color32),
    label: &str,
    aide: &str,
) {
    let gris = if etat.sombre { Color32::from_gray(110) } else { Color32::from_gray(150) };
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(10.0), gris);
    let taille = Vec2::new(galley.rect.width().max(38.0) + 6.0, 46.0);
    let (rect, reponse) = ui.allocate_exact_size(taille, egui::Sense::hover());
    icone(ui.painter(), rect.center() + egui::vec2(0.0, -7.0), gris);
    ui.painter().text(
        rect.center() + egui::vec2(0.0, 13.0),
        egui::Align2::CENTER_CENTER, label,
        FontId::proportional(10.0), gris,
    );
    reponse.on_hover_text(aide);
}
