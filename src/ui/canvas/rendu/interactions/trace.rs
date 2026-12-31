//! Aperçus et événements des tracés libre et multi-clics.
use super::*;

pub(crate) fn gere_trace(ctx: ContexteTrace<'_>) -> bool {
    let ContexteTrace { ui, etat, reponse, rect_canvas, pos_doc, espace, zoom, pal, ve, vd, mut modifie } = ctx;
    // Aperçu du tracé en cours (outils ligne/flèche/rect/ellipse/crayon/image)
    // d et c sont en coords DOCUMENT (ve() les convertit à l'écran) ; on utilise
    // pos_doc (aimanté) pour c afin que l'aperçu corresponde exactement à l'objet
    // créé au relâché — pas pos_clic qui est déjà en coords écran.
    if !etat.trace_clic_en_cours {
        if let (Some(d), Some(c)) = (etat.trace_depart, pos_doc) {
            if reponse.dragged_by(egui::PointerButton::Primary) {
                let pts: Vec<Pos2> = etat.trace_points.iter().map(|p| ve(Pos2::new(p[0], p[1]))).collect();
                dessine_apercu(ui, etat.outil, ve(d), ve(c), &pts, &pal, zoom);
            }
        }
    }
    // Aperçu du tracé multi-clics (Ligne/Flèche) : courbe lissée jusqu'au curseur.
    // On lit la position de SURVOL (hover_pos) et non interact_pointer_pos(), qui
    // vaut None tant qu'aucun bouton n'est enfoncé — sans quoi l'aperçu serait
    // invisible entre deux clics.
    if etat.trace_clic_en_cours {
        let survol = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|p| rect_canvas.contains(*p));
        if let Some(p_ecran) = survol {
            let p_doc = aimante(etat, vd(p_ecran));
            let mut pts = etat.trace_points.clone();
            let doublon = pts.last().map(|l| {
                let (dx, dy) = (l[0] - p_doc.x, l[1] - p_doc.y);
                (dx * dx + dy * dy).sqrt() * zoom < 3.0
            }).unwrap_or(false);
            if !doublon {
                pts.push([p_doc.x, p_doc.y]);
            }
            if pts.len() >= 2 {
                let lisse = courbe_lisse(&pts, 16);
                let epts: Vec<Pos2> = lisse.iter().map(|q| ve(Pos2::new(q[0], q[1]))).collect();
                ui.painter().add(Shape::line(epts, Stroke::new((1.5 * zoom).max(1.0), pal.selection)));
            }
            // sommets déjà cliqués, en petits points
            for s in &etat.trace_points {
                ui.painter().circle_filled(ve(Pos2::new(s[0], s[1])), 3.0, pal.selection);
            }
        }
    }

    // Outils de tracé : départ au pressé, fin au relâché (Espace réservé au panoramique).
    // Ligne/Flèche acceptent aussi le tracé multi-clics de l'original : chaque clic
    // ajoute un sommet, le double-clic (ou le clic droit) termine l'objet.
    if !espace
        && matches!(etat.outil, Outil::Ligne | Outil::Fleche | Outil::Rectangle | Outil::Ellipse | Outil::Crayon | Outil::Image | Outil::Prof | Outil::Regle | Outil::Texte)
    {
        let outil_ligne = matches!(etat.outil, Outil::Ligne | Outil::Fleche);
        // Point de départ = position réelle du PRESSÉ (et non drag_started, qui ne
        // se déclenche qu'après ~6 px de mouvement : les rectangles/ellipses
        // commençaient décalés par rapport au clic de l'utilisateur).
        let presse = reponse.is_pointer_button_down_on()
            && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary));
        if presse {
            // ne pas écraser un tracé multi-clics en cours
            if !(outil_ligne && etat.trace_clic_en_cours) {
                etat.trace_depart = pos_doc;
                etat.trace_points.clear();
            }
        }
        if reponse.dragged_by(egui::PointerButton::Primary) && etat.outil == Outil::Crayon {
            if let Some(c) = pos_doc { etat.trace_points.push([c.x, c.y]); }
        }
        if reponse.drag_stopped_by(egui::PointerButton::Primary) {
            if outil_ligne && etat.trace_clic_en_cours {
                // glisser pendant un tracé multi-clics : le point relâché devient
                // le sommet final et l'objet est créé
                if let Some(c) = pos_doc {
                    ajouter_sommet_trace(etat, c, zoom);
                    terminer_trace_ligne(etat, &mut modifie);
                }
            } else if let (Some(d), Some(c)) = (etat.trace_depart, pos_doc) {
                let id = etat.doc.next_id();
                let ill = match etat.outil {
                    Outil::Ligne => Some(Illustration::Ligne {
                        id, points: vec![[d.x, d.y], [c.x, c.y]], textes_attaches: Vec::new(),
                    }),
                    Outil::Fleche => Some(Illustration::Fleche {
                        id, points: vec![[d.x, d.y], [c.x, c.y]], textes_attaches: Vec::new(),
                    }),
                    Outil::Rectangle => Some(Illustration::Rectangle { id, x1: d.x, y1: d.y, x2: c.x, y2: c.y }),
                    Outil::Ellipse => Some(Illustration::Ellipse { id, x1: d.x, y1: d.y, x2: c.x, y2: c.y }),
                    Outil::Image => {
                        // L'image est créée avec un chemin vide ; app.rs ouvrira
                        // un dialogue de fichier pour laisser l'utilisateur choisir
                        // l'image (champ image_chemin_en_attente).
                        etat.image_chemin_en_attente = Some(id);
                        Some(Illustration::Image {
                            id, x1: d.x, y1: d.y, x2: c.x, y2: c.y,
                            chemin: String::new(),
                        })
                    }
                    Outil::Prof => {
                        // Cible par défaut : à gauche du rectangle, à mi-hauteur.
                        let (x1, y1, x2, y2) = if d.x < c.x { (d.x, d.y, c.x, c.y) } else { (c.x, c.y, d.x, d.y) };
                        let px = x1 - 150.0;
                        let py = (y1 + y2) * 0.5;
                        Some(Illustration::Prof { id, x1, y1, x2, y2, px, py, style1: 0 })
                    }
                    Outil::Regle => Some(Illustration::Regle { id, x1: d.x, y1: d.y, x2: c.x, y2: c.y }),
                    Outil::Texte => Some(Illustration::Titre {
                        id, x1: d.x, y1: d.y, x2: c.x, y2: c.y,
                        texte: String::new(),
                        style: crate::domain::model::default_titre_style(),
                        flags: crate::domain::model::default_titre_flags(),
                        fond: Default::default(),
                        titre_loo: None,
                    }),
                    Outil::Crayon => {
                        let mut pts = vec![[d.x, d.y]];
                        pts.extend(etat.trace_points.iter().copied());
                        Some(Illustration::Crayon { id, points: pts, textes_attaches: Vec::new() })
                    }
                    _ => None,
                };
                if let Some(i) = ill { etat.doc.illustrations.push(i); modifie = true; }
            }
            if !(outil_ligne && etat.trace_clic_en_cours) {
                etat.trace_depart = None;
                etat.trace_points.clear();
            }
        }
        // clic simple (relâché sans glisser) : sommet du tracé multi-clics ;
        // le double-clic termine l'objet
        if outil_ligne && reponse.clicked() {
            if reponse.double_clicked() {
                terminer_trace_ligne(etat, &mut modifie);
            } else if let Some(c) = pos_doc {
                if etat.trace_clic_en_cours {
                    ajouter_sommet_trace(etat, c, zoom);
                } else {
                    // premier clic : démarre le tracé multi-clics
                    etat.trace_clic_en_cours = true;
                    etat.trace_depart = Some(c);
                    etat.trace_points.clear();
                    etat.trace_points.push([c.x, c.y]);
                }
            }
        }
    }

    modifie
}

