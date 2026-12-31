//! Réémission fraîche du RECT d'une contrainte d'intégrité.
//! Responsabilité : rejouer les quatre coordonnées originales, les translater
//! lors d'un déplacement, et refuser tout rejeu après une édition non prouvée.

use crate::domain::model::*;
use super::super::plan::Plan;

#[allow(clippy::too_many_arguments)]
pub(crate) fn rect_contrainte_pour_ecriture(
    contrainte_id: u32,
    x: f32,
    y: f32,
    rayon: i32,
    type_contrainte: i32,
    nom: &str,
    commentaire: &str,
    script_sql: &str,
    original: Option<&ContrainteRectLoo>,
    plan: &mut Plan,
) -> [i32; 4] {
    let Some(original) = original else {
        return [0; 4];
    };
    let source = &original.semantics;
    let frais = original.version == 51
        && source.contrainte_id == contrainte_id
        && source.rayon == rayon
        && source.type_contrainte == type_contrainte
        && source.nom.as_str() == nom
        && source.commentaire.as_str() == commentaire
        && source.script_sql.as_str() == script_sql;
    if !frais {
        plan.avertissements.push(format!(
            "contrainte {contrainte_id} : rectangle original non rejoué (layout ou sémantique modifiés), valeurs nulles conservées"
        ));
        return [0; 4];
    }

    // Le fichier stocke des i32 : le delta est celui des centres réellement
    // sérialisés, pas celui des coordonnées f32 intermédiaires du modèle.
    let dx = (x as i32).wrapping_sub(source.x);
    let dy = (y as i32).wrapping_sub(source.y);
    [
        original.rect[0].wrapping_add(dx),
        original.rect[1].wrapping_add(dy),
        original.rect[2].wrapping_add(dx),
        original.rect[3].wrapping_add(dy),
    ]
}
