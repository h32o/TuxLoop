//! Peinture des illustrations sous les objets métier.
use super::*;

pub(crate) fn dessine_illustrations(ctx: ContextePeinture<'_>) {
    let ContextePeinture { ui, etat, pal, zoom, ve, trait_, .. } = ctx;
    // --- Illustrations (sous les objets) — masquées si la case est décochée ---
    if etat.voir_illustrations {
        for ill in &etat.doc.illustrations {
        let sel = etat.selection.contient(Cible::Illustration(ill.id()));
        let tr = if sel { Stroke::new(2.0 * zoom, pal.selection) } else { trait_(1.0) };
        let col_texte = if sel { pal.selection } else { pal.texte };
        match ill {
            Illustration::Texte { x, y, texte, .. } => {
                ui.painter().text(ve(Pos2::new(*x, *y)), egui::Align2::LEFT_TOP, texte,
                    egui::FontId::proportional(14.0 * zoom), col_texte);
            }
            Illustration::Ligne { points, .. } => {
                if points.len() >= 2 {
                    // comme l'original, les sommets sont reliés par une courbe lissée
                    let lisse = courbe_lisse(points, 16);
                    let pts: Vec<Pos2> = lisse.iter().map(|p| ve(Pos2::new(p[0], p[1]))).collect();
                    ui.painter().add(Shape::line(pts, tr));
                }
            }
            Illustration::Fleche { points, .. } => {
                if points.len() >= 2 {
                    let lisse = courbe_lisse(points, 16);
                    let pts: Vec<Pos2> = lisse.iter().map(|p| ve(Pos2::new(p[0], p[1]))).collect();
                    ui.painter().add(Shape::line(pts.clone(), tr));
                    // une seule pointe, au dernier sommet, orientée par la tangente finale
                    let n = pts.len();
                    dessine_pointe(ui.painter(), pts[n - 2], pts[n - 1], &pal, zoom);
                }
            }
            Illustration::Rectangle { x1, y1, x2, y2, .. } => {
                let r = Rect::from_two_pos(ve(Pos2::new(*x1, *y1)), ve(Pos2::new(*x2, *y2)));
                ui.painter().rect_stroke(r, 0.0, tr);
            }
            Illustration::Ellipse { x1, y1, x2, y2, .. } => {
                let r = Rect::from_two_pos(ve(Pos2::new(*x1, *y1)), ve(Pos2::new(*x2, *y2)));
                ui.painter().add(Shape::line(polyligne_ellipse(r), tr));
            }
            Illustration::Crayon { points, .. } => {
                if points.len() >= 2 {
                    let pts: Vec<Pos2> = points.iter().map(|p| ve(Pos2::new(p[0], p[1]))).collect();
                    ui.painter().add(Shape::line(pts, tr));
                }
            }
            Illustration::Image { x1, y1, x2, y2, chemin, .. } => {
                let r = Rect::from_two_pos(ve(Pos2::new(*x1, *y1)), ve(Pos2::new(*x2, *y2)));
                // Essaie de charger l'image depuis le chemin stocké.
                if let Some(tex) = texture_image(ui.ctx(), chemin) {
                    let size = tex.size_vec2();
                    // Préserver le ratio dans le rect cible.
                    let scale = (r.width() / size.x).min(r.height() / size.y);
                    let draw_size = size * scale;
                    let draw_rect = Rect::from_center_size(r.center(), draw_size);
                    ui.painter().image(
                        tex.id(),
                        draw_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                } else {
                    // Placeholder : rectangle + croix + nom de fichier.
                    ui.painter().rect_stroke(r, 0.0, tr);
                    let croix = Stroke::new(1.0 * zoom, pal.texte_secondaire);
                    ui.painter().line_segment([r.left_top(), r.right_bottom()], croix);
                    ui.painter().line_segment([r.left_bottom(), r.right_top()], croix);
                    let nom = chemin.rsplit(|c| c == '\\' || c == '/').next().unwrap_or(chemin);
                    ui.painter().text(r.center_bottom(), egui::Align2::CENTER_TOP,
                        nom, egui::FontId::proportional(10.0 * zoom), col_texte);
                }
            }
            Illustration::Prof { x1, y1, x2, y2, px, py, style1, .. } => {
                // Image du professeur extraite de Looping.exe (PNG 100x100).
                // style1 sélectionne l'image (0=prof.png, 1=prof2.png) et le côté
                // de départ de la flèche (0=gauche, 1=droite).
                // REA 2026-12-27 : scratchpad/rea-prof-findings.md.
                let r = Rect::from_two_pos(ve(Pos2::new(*x1, *y1)), ve(Pos2::new(*x2, *y2)));
                let tex = texture_prof(ui.ctx(), *style1);
                let size = tex.size_vec2();
                // Préserver le ratio de l'image dans le rect cible
                let scale = (r.width() / size.x).min(r.height() / size.y);
                let draw_size = size * scale;
                let draw_rect = Rect::from_center_size(r.center(), draw_size);
                ui.painter().image(
                    tex.id(),
                    draw_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    egui::Color32::WHITE,
                );

                // Flèche pointillée courbe de la baguette vers la cible (px, py).
                // L'original trace une courbe de Bézier quadratique qui arquée
                // vers le haut, avec de petits points et une pointe triangulaire pleine.
                // style1=0 : départ côté gauche (baguette vers (6,0) du PNG).
                // style1=1 : départ côté droit (image mirrorée, baguette vers (94,0)).
                // REA 2026-12-27 : scratchpad/rea-prof-findings.md.
                let stick_tip = if *style1 == 0 {
                    Pos2::new(
                        draw_rect.left() + draw_rect.width() * 0.06,
                        draw_rect.top() + draw_rect.height() * 0.02,
                    )
                } else {
                    Pos2::new(
                        draw_rect.right() - draw_rect.width() * 0.06,
                        draw_rect.top() + draw_rect.height() * 0.02,
                    )
                };
                let target = ve(Pos2::new(*px, *py));
                let delta = target - stick_tip;
                let dist = delta.length();
                if dist > 4.0 * zoom {
                    let col = pal.texte;
                    // Point de contrôle : au-dessus du milieu pour que l'arc monte.
                    // On choisit le côté qui donne un Y plus petit (plus haut à l'écran).
                    let mid = stick_tip + delta * 0.5;
                    let dir = delta / dist;
                    let normal = Vec2::new(-dir.y, dir.x);
                    let arc_height = dist * 0.35;
                    let ctrl = if normal.y < 0.0 {
                        mid + normal * arc_height
                    } else {
                        mid - normal * arc_height
                    };
                    // Échantillonnage de la courbe de Bézier quadratique
                    let dot_r = 1.2 * zoom;
                    let arrow_len = 12.0 * zoom;
                    let curve_len = dist * 1.15; // approximation de la longueur de l'arc
                    let dot_spacing = 6.0 * zoom;
                    let n_dots = (curve_len / dot_spacing).max(2.0) as usize;
                    // Points le long de la courbe (en s'arrêtant avant la pointe)
                    for i in 0..n_dots {
                        let t = (i as f32 / n_dots as f32) * (1.0 - arrow_len / curve_len);
                        let it = 1.0 - t;
                        let pt = stick_tip.to_vec2() * (it * it)
                            + ctrl.to_vec2() * (2.0 * it * t)
                            + target.to_vec2() * (t * t);
                        ui.painter().circle_filled(Pos2::new(pt.x, pt.y), dot_r, col);
                    }
                    // Pointe de flèche triangulaire pleine à la cible.
                    // Direction tangente à la courbe en t=1 : target - ctrl
                    let tangent = (target - ctrl).normalized();
                    let tn = Vec2::new(-tangent.y, tangent.x);
                    let tip = target;
                    let back = tip - tangent * arrow_len;
                    let wing = 5.0 * zoom;
                    let tri = vec![
                        tip,
                        back + tn * wing,
                        back - tn * wing,
                    ];
                    ui.painter().add(Shape::convex_polygon(tri, col, Stroke::NONE));
                }
            }
            Illustration::Regle { x1, y1, x2, y2, .. } => {
                // Boîte jaune avec coin corné (dog-ear) comme l'original
                let r = Rect::from_two_pos(ve(Pos2::new(*x1, *y1)), ve(Pos2::new(*x2, *y2)));
                let ear = 12.0 * zoom;
                // corps de la boîte (sans le coin supérieur droit)
                let body = vec![
                    r.left_top(),
                    Pos2::new(r.right() - ear, r.top()),
                    Pos2::new(r.right(), r.top() + ear),
                    r.right_bottom(),
                    r.left_bottom(),
                ];
                ui.painter().add(Shape::convex_polygon(body, pal.fond_objet, tr));
                // pli du coin
                ui.painter().line_segment(
                    [Pos2::new(r.right() - ear, r.top()), Pos2::new(r.right() - ear, r.top() + ear)],
                    tr,
                );
                ui.painter().line_segment(
                    [Pos2::new(r.right() - ear, r.top() + ear), Pos2::new(r.right(), r.top() + ear)],
                    tr,
                );
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER,
                    "Règle", egui::FontId::proportional(12.0 * zoom), col_texte);
            }
            Illustration::Titre { x1, y1, x2, y2, texte, style, .. } => {
                // Zone de texte avec bordure (CDrawTitre) — comme l'original.
                // style = 8×i32 bruts (@+0x3a4) : contour, fond, alignement, couleurs.
                // style[4] = couleur COLORREF (observé 0xC0C0C0 = argenté).
                let r = Rect::from_two_pos(ve(Pos2::new(*x1, *y1)), ve(Pos2::new(*x2, *y2)));
                // Couleur du contour depuis style[4] (COLORREF Windows : 0x00BBGGRR)
                let couleur_ref = style[4] as u32;
                let cr = (couleur_ref & 0xFF) as u8;
                let cg = ((couleur_ref >> 8) & 0xFF) as u8;
                let cb = ((couleur_ref >> 16) & 0xFF) as u8;
                let couleur_contour = egui::Color32::from_rgb(cr, cg, cb);
                // style[0] = afficher contour (1 observé)
                if style[0] != 0 {
                    let epaisseur = if style[1] > 0 { style[1] as f32 } else { 1.0 };
                    ui.painter().rect_stroke(r, 0.0, Stroke::new(epaisseur * zoom, couleur_contour));
                }
                // style[2] = afficher fond (1 observé)
                if style[2] != 0 {
                    ui.painter().rect_filled(r, 0.0, couleur_contour.linear_multiply(0.15));
                }
                if !texte.is_empty() {
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER,
                        texte, egui::FontId::proportional(14.0 * zoom), col_texte);
                }
            }
            Illustration::Contrainte { x, y, rayon, type_contrainte, liens, .. } => {
                // Liens vers les entités/associations reliées (CDrawArcContrainte)
                let c = ve(Pos2::new(*x, *y));
                let lien_stroke = Stroke::new(1.0 * zoom, pal.texte_secondaire);
                for &lid in liens {
                    let cible = etat.doc.entites.iter().find(|e| e.id == lid)
                        .map(|e| Pos2::new(e.x + e.largeur / 2.0, e.y + 20.0))
                        .or_else(|| etat.doc.associations.iter().find(|a| a.id == lid)
                            .map(|a| Pos2::new(a.x + a.largeur / 2.0, a.y + a.hauteur / 2.0)));
                    if let Some(tc) = cible {
                        ui.painter().line_segment([c, ve(tc)], lien_stroke);
                    }
                }
                // Marqueur ponctuel : cercle jaune avec la lettre de type.
                // Le rayon vient du fichier (@+0x3e0, 18 ou 23 observé sur sonde Wine).
                let radius = (*rayon as f32).max(8.0) * zoom;
                ui.painter().circle_filled(c, radius, pal.fond_objet);
                ui.painter().circle_stroke(c, radius, tr);
                let label = crate::domain::model::label_type_contrainte(*type_contrainte);
                ui.painter().text(c, egui::Align2::CENTER_CENTER,
                    label, egui::FontId::proportional(10.0 * zoom), col_texte);
            }
            Illustration::Cif { x, y, rayon, type_cif, liens, .. } => {
                // CIF (CDrawCif) : cercle + libellé de type + lignes vers les cibles.
                // Même rendu que Contrainte (analogie validée REA 2026-12-27).
                let c = ve(Pos2::new(*x, *y));
                let lien_stroke = Stroke::new(1.0 * zoom, pal.texte_secondaire);
                for cl in liens {
                    let cible = if cl.est_entite {
                        etat.doc.entites.iter().find(|e| e.id == cl.cible_id)
                            .map(|e| Pos2::new(e.x + e.largeur / 2.0, e.y + 20.0))
                    } else {
                        etat.doc.associations.iter().find(|a| a.id == cl.cible_id)
                            .map(|a| Pos2::new(a.x + a.largeur / 2.0, a.y + a.hauteur / 2.0))
                    };
                    if let Some(tc) = cible {
                        if cl.points.is_empty() {
                            ui.painter().line_segment([c, ve(tc)], lien_stroke);
                        } else {
                            let mut pts: Vec<Pos2> = vec![c];
                            for p in &cl.points {
                                pts.push(ve(Pos2::new(p[0], p[1])));
                            }
                            pts.push(ve(tc));
                            ui.painter().add(Shape::line(pts, lien_stroke));
                        }
                    }
                }
                let radius = (*rayon as f32).max(8.0) * zoom;
                ui.painter().circle_filled(c, radius, pal.fond_objet);
                ui.painter().circle_stroke(c, radius, tr);
                let label = crate::domain::model::label_type_contrainte(*type_cif);
                ui.painter().text(c, egui::Align2::CENTER_CENTER,
                    label, egui::FontId::proportional(10.0 * zoom), col_texte);
            }
        }
        }
    }
}
