//! Politique d'écriture des textes d'une contrainte d'intégrité.

use crate::domain::model::*;
use super::super::plan::Plan;
use super::textes_objets::{csl1_commentaire, plan_nom};

fn lignes_sql(script: &str) -> Vec<String> {
    if script.is_empty() {
        return Vec::new();
    }
    script
        .split('\n')
        .map(|ligne| ligne.strip_suffix('\r').unwrap_or(ligne).to_string())
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_textes_contrainte(
    plan: &mut Plan,
    id_nom: i32,
    id_type: i32,
    id_comment: i32,
    parent: i32,
    nom: &str,
    commentaire: &str,
    script_sql: &str,
    type_contrainte: i32,
    original: Option<&TextesContrainteLoo>,
) {
    let objet = original.map(|t| &t.textes_objet);
    plan_nom(plan, id_nom, parent, nom, objet);

    // Après édition, une entrée est écrite par ligne. Pour un retour à vide,
    // on conserve la forme vide historique si elle était déjà celle du source.
    let vide_defaut = [String::new()];
    let forme_vide = original
        .filter(|t| t.textes_objet.commentaire_source.is_empty())
        .map(|t| t.textes_objet.slot2_csl1.as_slice())
        .unwrap_or(&vide_defaut);
    let lignes_commentaire = csl1_commentaire(commentaire, objet, forme_vide);

    let mut csl1 = vec![String::new()];
    let mut csl2 = lignes_sql(script_sql);
    let mut v4d8 = 0;
    let mut texte = String::new();
    let mut p458 = 0;
    let mut p45c = 0;
    let mut u4dc = 1;
    let mut n_elements = 1;
    let mut elements = Plan::element_type_cif(type_contrainte);

    if let Some(t) = original {
        csl1 = t.slot1_csl1.clone();
        if t.script_sql_source == script_sql {
            csl2 = t.slot1_csl2.clone();
        }
        v4d8 = t.slot1_v4d8;
        texte = t.slot1_texte.clone();
        p458 = t.slot1_p458;
        p45c = t.slot1_p45c;
        u4dc = t.slot1_u4dc;
        if t.type_source == type_contrainte {
            n_elements = t.slot1_n_elements;
            elements = t.slot1_elements.clone();
        } else if !t.slot1_elements.is_empty() {
            plan.avertissements.push(format!(
                "contrainte « {nom} » : élément de type original non rejoué : type modifié"
            ));
        }
    }

    plan.push_texte_complet(
        id_type, &csl1, &csl2, v4d8, &texte, &elements, n_elements,
        u4dc, p458, p45c, parent,
    );
    plan.push_texte(id_comment, &lignes_commentaire, &[], 0, 2, 0, 0, parent);
}
