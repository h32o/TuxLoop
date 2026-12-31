//! Rendu du lien pointillé d'une boîte `CDrawEntiteUML` vers sa relation parente.
use super::*;

pub(crate) fn dessine_lien_parent(ctx: ContextePeinture<'_>, e: &crate::domain::model::Entite) {
    let ContextePeinture { ui, etat, zoom, ve, trait_, .. } = ctx;
    let Some(parent) = e.uml_loo.as_ref().and_then(|u| u.parent) else { return };
    let Some(relation) = etat.doc.association(parent) else { return };
    let depart = rect_de_assoc(relation).center();
    let arrivee = centre_entite_entier(e);
    pointilles(ui.painter(), ve(depart), ve(arrivee), trait_(1.0), zoom);
}

/// Centre calculé avec la division entière du rectangle MFC, pas le centre
/// flottant d'egui (les deux diffèrent d'un demi-point sur les dimensions impaires).
fn centre_entite_entier(e: &crate::domain::model::Entite) -> Pos2 {
    let l = e.x as i32;
    let t = e.y as i32;
    let r = l + e.largeur as i32;
    let b = t + e.hauteur_externe();
    Pos2::new(((l + r) / 2) as f32, ((t + b) / 2) as f32)
}

/// Style 2 (`PS_DOT`) de l'original : courts traits séparés par des trous.
fn pointilles(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: Stroke, zoom: f32) {
    let delta = b - a;
    let longueur = delta.length();
    if longueur <= f32::EPSILON {
        return;
    }
    let direction = delta / longueur;
    let trait_long = (2.0 * zoom).max(1.0);
    let pas = (5.0 * zoom).max(1.0);
    let mut debut = 0.0;
    while debut < longueur {
        let fin = (debut + trait_long).min(longueur);
        painter.line_segment([a + direction * debut, a + direction * fin], stroke);
        debut += pas;
    }
}

#[cfg(test)]
mod tests {
    use super::centre_entite_entier;
    use crate::domain::model::Entite;

    fn entite(x: f32, y: f32, largeur: f32, hauteur: i32) -> Entite {
        Entite {
            id: 1,
            nom: String::new(),
            commentaire: String::new(),
            x,
            y,
            largeur,
            hauteur_stockee: Some(hauteur),
            uml_loo: None,
            slot2_csl1_loo: None,
            textes_loo: None,
            rubriques: Vec::new(),
        }
    }

    #[test]
    fn centres_entiers_identiques_aux_records_originaux() {
        let cassure = entite(2600.0, 1125.0, 179.0, 111);
        assert_eq!(centre_entite_entier(&cassure).to_vec2(), eframe::egui::vec2(2689.0, 1180.0));
        let ligue = entite(690.0, 410.0, 162.0, 61);
        assert_eq!(centre_entite_entier(&ligue).to_vec2(), eframe::egui::vec2(771.0, 440.0));
    }
}
