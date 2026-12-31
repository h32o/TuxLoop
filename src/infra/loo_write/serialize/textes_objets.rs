//! Politique commune des textes de nom et de commentaire d'une entité ou
//! d'une association. Les charges originales ne sont rejouées que si leur
//! valeur sémantique n'a pas changé.

use crate::domain::model::TextesObjetLoo;
use super::super::plan::Plan;

pub(crate) fn plan_nom(
    plan: &mut Plan,
    id_texte: i32,
    parent: i32,
    nom: &str,
    original: Option<&TextesObjetLoo>,
) {
    if let Some(texte) = original {
        if texte.nom_source == nom {
            plan.push_texte_avec_texte(
                id_texte, &texte.slot0_csl1, &texte.slot0_texte,
                &[], 0, 0, 0, 0, parent,
            );
            return;
        }
        if !texte.slot0_texte.is_empty() {
            plan.avertissements.push(format!(
                "nom court original « {} » non rejoué : nom modifié",
                texte.slot0_texte
            ));
        }
    }
    plan.push_texte(id_texte, &[nom.to_string()], &[], 0, 0, 0, 0, parent);
}

/// Forme du texte slot 2. Tant que le commentaire est inchangé, la liste
/// originale est reprise à l'identique. Après édition, une entrée est écrite
/// par ligne ; le retour à vide utilise la forme vide historique de l'objet.
pub(crate) fn csl1_commentaire(
    commentaire: &str,
    original: Option<&TextesObjetLoo>,
    forme_vide: &[String],
) -> Vec<String> {
    if let Some(texte) = original {
        if texte.commentaire_source == commentaire {
            return texte.slot2_csl1.clone();
        }
    }
    if commentaire.is_empty() {
        return forme_vide.to_vec();
    }
    commentaire
        .split('\n')
        .map(|ligne| ligne.strip_suffix('\r').unwrap_or(ligne).to_string())
        .collect()
}
