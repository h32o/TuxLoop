//! Rendu principal de la feuille et interactions souris/clavier.
//! Extrait de ui/canvas.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use egui::{Pos2, Rect, Stroke, Vec2};
use crate::domain::model::Boite;
use super::ciblage::*;

mod paint;
mod interactions;

pub struct ResultatCanvas {
    pub rect: Rect,
    pub modifie: bool,
}

/// Dessine la feuille + gère les interactions. `etat.doc` est modifié directement.
pub fn dessine(ui: &mut egui::Ui, etat: &mut crate::app::Etat) -> ResultatCanvas {
    let mut pal = crate::ui::theme::palette(etat.sombre);
    // Couleurs du document lues du blob .loo (prioritaires sur la palette
    // claire par défaut). REA 2026-12-27 : scratchpad/rea-themes-findings.md §4.
    if !etat.sombre {
        let c = &etat.doc.couleurs;
        pal.fond_objet = egui::Color32::from_rgb(c.fond_entite[0], c.fond_entite[1], c.fond_entite[2]);
        pal.fond_entete = egui::Color32::from_rgb(c.fond_entete[0], c.fond_entete[1], c.fond_entete[2]);
        pal.fond_assoc = egui::Color32::from_rgb(c.fond_assoc[0], c.fond_assoc[1], c.fond_assoc[2]);
    }
    // Couleurs supplémentaires du document (héritage m_7b0, ombre m_554) —
    // lues du blob, indépendantes du thème clair/sombre comme les précédentes.
    // REA 2026-12-27 : scratchpad/rea-render-entite-findings.md §5.4.
    let coul_heritage = {
        let c = &etat.doc.couleurs.fond_heritage;
        egui::Color32::from_rgb(c[0], c[1], c[2])
    };
    let coul_ombre = {
        let c = &etat.doc.couleurs.ombre;
        egui::Color32::from_rgb(c[0], c[1], c[2])
    };
    let decal_ombre = (etat.doc.ombre_decalage + 1) as f32; // m_8+1 = 6 unités doc
    let rect_canvas = ui.available_rect_before_wrap();
    // La feuille est infinie mais confinée à son panneau : tout est rogné ici.
    ui.set_clip_rect(rect_canvas);
    let mut modifie = false;

    // --- Entrées souris/clavier : panoramique + zoom ---
    let reponse = ui.interact(rect_canvas, egui::Id::new("canvas_mcd"), egui::Sense::click_and_drag());
    // egui-winit traduit Ctrl+roulette en Event::Zoom (facteur) SANS Event::Scroll, et la
    // roulette simple en Event::Scroll : on lit les deltas BRUTS (pleins dès la frame de
    // l'événement, contrairement à smooth_scroll_delta qui étale le delta sur plusieurs
    // frames — or egui ne repeint que sur événement, le reste serait perdu).
    let (scroll, zoom_delta, mods) =
        ui.input(|i| (i.raw_scroll_delta, i.zoom_delta(), i.modifiers));
    let espace = ui.input(|i| i.key_down(egui::Key::Space));
    let milieu = ui.input(|i| i.pointer.middle_down());
    // La molette ne concerne que la feuille : pas les volets ni le ruban.
    let survol_feuille = ui
        .input(|i| i.pointer.hover_pos())
        .map(|p| rect_canvas.contains(p))
        .unwrap_or(false);
    // Les flèches ne déplacent pas la feuille pendant la saisie dans un champ de texte.
    let champ_actif = ui.ctx().memory(|m| m.focused().is_some());
    // Zoom molette : Ctrl+roulette (Event::Zoom) ; repli sur Ctrl+scroll brut.
    let facteur_molette = if survol_feuille && zoom_delta != 1.0 {
        Some(zoom_delta)
    } else if survol_feuille && mods.ctrl && scroll.y != 0.0 {
        Some((scroll.y / 200.0_f32).exp())
    } else {
        None
    };
    if let Some(facteur) = facteur_molette {
        // Zoom centré sur le curseur
        if let Some(p) = ui.input(|i| i.pointer.hover_pos()) {
            let z2 = (etat.zoom * facteur).clamp(0.05, 8.0);
            let o = etat.origine.get_or_insert(rect_canvas.min);
            let d = Pos2::new(
                (p.x - o.x) / etat.zoom.max(0.05),
                (p.y - o.y) / etat.zoom.max(0.05),
            );
            etat.origine = Some(Pos2::new(p.x - d.x * z2, p.y - d.y * z2));
            etat.zoom = z2;
        }
    } else {
        // Panoramique : roulette, bouton du milieu, Espace + glisser, flèches du clavier
        let mut pan = Vec2::ZERO;
        if survol_feuille {
            pan += scroll;
            if !champ_actif {
                let f = ui.input(|i| {
                    Vec2::new(
                        if i.key_down(egui::Key::ArrowRight) {
                            1.0
                        } else if i.key_down(egui::Key::ArrowLeft) {
                            -1.0
                        } else {
                            0.0
                        },
                        if i.key_down(egui::Key::ArrowDown) {
                            1.0
                        } else if i.key_down(egui::Key::ArrowUp) {
                            -1.0
                        } else {
                            0.0
                        },
                    )
                });
                pan += f * 40.0;
            }
        }
        if milieu || espace {
            pan += ui.input(|i| i.pointer.delta());
        }
        if pan != Vec2::ZERO {
            let o = etat.origine.get_or_insert(rect_canvas.min);
            etat.origine = Some(*o + pan);
        }
    }

    // Le zoom : le document vit en coordonnées doc, la feuille en coordonnées écran.
    // écran = origine + doc × zoom ; entrées = doc = (écran − origine) ÷ zoom
    let zoom = etat.zoom.max(0.05);
    let origine = etat.origine.unwrap_or(rect_canvas.min);
    let vt = etat.voir_types;
    let vr = etat.voir_rubriques;
    let uml = etat.formalisme == crate::domain::model::Formalisme::Uml;
    let mld = etat.formalisme == crate::domain::model::Formalisme::Mld;
    // Couleur de fond des classes UML (crème/beige, observée sur captures original)
    let fond_uml = egui::Color32::from_rgb(0xF5, 0xF5, 0xDC);
    // Couleur de fond des tables MLD (gris clair, observée sur capture Wine MLD)
    let fond_mld = egui::Color32::from_rgb(0xD3, 0xD3, 0xD3);
    // Bleu italique pour les colonnes FK en MLD (observé sur capture Wine)
    let bleu_fk = egui::Color32::from_rgb(0x00, 0x00, 0xCC);
    let ve = |p: Pos2| Pos2::new(origine.x + p.x * zoom, origine.y + p.y * zoom);
    let vd = |p: Pos2| Pos2::new((p.x - origine.x) / zoom, (p.y - origine.y) / zoom);
    let re = |r: Rect| Rect::from_min_size(ve(r.min), Vec2::new(r.width() * zoom, r.height() * zoom));
    let rec = |b: Boite| re(Rect::from_min_size(Pos2::new(b.x, b.y), Vec2::new(b.l, b.h)));
    let trait_ = |w: f32| Stroke::new(w * zoom, pal.bord);

    // En MLD : dérive les tables relationnelles pour connaître PK/FK par entité.
    // Défini ici (avant les héritages) car utilisé par le rendu MLD des entités
    // ET par les notes de contrainte d'héritage.
    let tables_mld: std::collections::HashMap<String, crate::domain::iogen::TableMldVue> = if mld {
        crate::domain::iogen::deriver_vue_mld(&etat.doc)
            .into_iter()
            .map(|t| (t.nom.clone(), t))
            .collect()
    } else {
        std::collections::HashMap::new()
    };
    // Rect MLD d'une entité : dimensionné pour contenir toutes les colonnes
    // dérivées (FK migrées incluses), pas seulement les rubriques d'origine.
    let hauteur_entete = etat.doc.hauteur_entete as f32;
    let rect_mld = |e: &crate::domain::model::Entite| -> Rect {
        let nom_table = crate::domain::iogen::normalise(&e.nom);
        let table = tables_mld.get(&nom_table);
        let nb_cols = table.map(|t| t.colonnes.len()).unwrap_or(e.rubriques.len());
        let h_doc = hauteur_entete + 6.0 + nb_cols.max(1) as f32 * 14.0 + 4.0;
        let mut l_doc = e.largeur.max(80.0);
        if let Some(t) = table {
            for col in &t.colonnes {
                let w_estime = col.nom.len() as f32 * 7.0 + 16.0;
                if w_estime > l_doc { l_doc = w_estime; }
            }
            let w_titre = nom_table.len() as f32 * 8.0 + 16.0;
            if w_titre > l_doc { l_doc = w_titre; }
        }
        Rect::from_min_size(Pos2::new(e.x, e.y), Vec2::new(l_doc, h_doc.max(60.0)))
    };

    {
        let peinture = paint::ContextePeinture {
            ui: &*ui,
            etat: &*etat,
            pal: &pal,
            zoom,
            origine,
            rect_canvas,
            vt,
            vr,
            uml,
            mld,
            fond_uml,
            fond_mld,
            bleu_fk,
            coul_heritage,
            coul_ombre,
            decal_ombre,
            tables_mld: &tables_mld,
            ve: &ve,
            re: &re,
            rec: &rec,
            trait_: &trait_,
            rect_mld: &rect_mld,
        };
        paint::dessine_fond_grille(peinture);
        paint::dessine_illustrations(peinture);
        paint::dessine_heritages(peinture);
        paint::dessine_liens(peinture);
        paint::dessine_poignees_cassure(peinture);
        paint::dessine_entites(peinture);
        paint::dessine_fleches_fk_mld(peinture);
        paint::dessine_associations_mcd(peinture);
        paint::dessine_poignees_redimensionnement(peinture);
    }

    // --- Interactions ---
    let pos_clic = reponse.interact_pointer_pos();
    let pos_doc_trace = pos_clic.map(|p| aimante(etat, vd(p)));
    modifie = interactions::gere_trace(interactions::ContexteTrace {
        ui: &mut *ui,
        etat: &mut *etat,
        reponse: &reponse,
        rect_canvas,
        pos_doc: pos_doc_trace,
        espace,
        zoom,
        pal: &pal,
        ve: &ve,
        vd: &vd,
        modifie,
    });

    let pos_doc = pos_clic.map(vd);
    let pos_doc_aim = pos_doc.map(|p| aimante(etat, p));
    modifie = interactions::gere_clics(interactions::ContexteClics {
        etat: &mut *etat,
        reponse: &reponse,
        pos_doc,
        pos_doc_aim,
        espace,
        mods: &mods,
        zoom,
        vt,
        vr,
        modifie,
    });

    modifie = interactions::gere_glisser(interactions::ContexteGlisser {
        ui: &mut *ui,
        etat: &mut *etat,
        reponse: &reponse,
        pos_clic,
        pos_doc,
        espace,
        mods: &mods,
        zoom,
        vt,
        vr,
        pal: &pal,
        ve: &ve,
        rec: &rec,
        modifie,
    });
    ResultatCanvas { rect: rect_canvas, modifie }
}
