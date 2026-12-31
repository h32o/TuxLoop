//! Textes attachés aux entités et associations, et codes de cardinalité.
use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;

/// Texte affiché d'un CDrawTexte : les lignes de la CStringList 1, sinon le champ texte.
pub(crate) fn texte_affiche(rec: &Record) -> String {
    if rec.csl1.iter().any(|s| !s.is_empty()) {
        rec.csl1.join("\n")
    } else {
        rec.texte.clone()
    }
}

/// Cible d'attachement des textes : une entité ou une association du document.
#[derive(Clone, Copy)]
pub(crate) enum Cible {
    Entite(usize),
    Association(usize),
}

/// Capture seulement l'ambiguïté observée d'un texte slot 2 sémantiquement vide :
/// aucune chaîne (`[]`) ou une chaîne vide (`[""]`). Les autres formes restent
/// régénérables par le modèle et ne sont pas figées dans ces métadonnées.
pub(crate) fn capture_slot2_csl1_vide(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
) -> Option<Vec<String>> {
    let tid = rec.block[2];
    if tid == 0 { return None; }
    let index = par_id.get(&tid).copied()?;
    let texte = records.get(index)?;
    if texte.classe != "CDrawTexte" || !texte.csl1.join("\n").is_empty() {
        return None;
    }
    Some(texte.csl1.clone())
}

/// Retourne le texte d'un slot s'il existe et si c'est bien un `CDrawTexte`.
fn texte_slot<'a>(
    records: &'a [Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    slot: usize,
) -> Option<&'a Record> {
    let tid = rec.block[slot];
    if tid == 0 { return None; }
    let texte = records.get(par_id.get(&tid).copied()?)?;
    if texte.classe != "CDrawTexte" { return None; }
    Some(texte)
}

/// Capture les formes complètes des textes slots 0 et 2 après l'attachement du
/// nom. Le commentaire sémantique est joint par `\n` ; les listes restent brutes
/// pour distinguer notamment `[]`, `[""]` et plusieurs lignes.
pub(crate) fn capture_textes_objet(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    nom_source: &str,
) -> (String, Option<TextesObjetLoo>) {
    let slot0 = texte_slot(records, par_id, rec, 0);
    let slot2 = texte_slot(records, par_id, rec, 2);
    if slot0.is_none() && slot2.is_none() {
        return (String::new(), None);
    }
    let commentaire = slot2.map(|t| t.csl1.join("\n")).unwrap_or_default();
    let textes = TextesObjetLoo {
        nom_source: nom_source.to_string(),
        slot0_csl1: slot0.map(|t| t.csl1.clone()).unwrap_or_default(),
        slot0_texte: slot0.map(|t| t.texte.clone()).unwrap_or_default(),
        commentaire_source: commentaire.clone(),
        slot2_csl1: slot2.map(|t| t.csl1.clone()).unwrap_or_default(),
    };
    (commentaire, Some(textes))
}

/// Attache les textes d'une entité ou d'une association d'après les slots 1-3 de
/// son bloc de liaison : nom, porteur de rubriques, vide. La classification se
/// fait par le contenu (éléments → porteur ; chaîne non vide → nom).
pub(crate) fn attache_textes(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    doc: &mut Document,
    cible: Cible,
) {
    for slot in &rec.block[0..3] {
        if *slot == 0 { continue; }
        let Some(&i) = par_id.get(slot) else { continue };
        let t = &records[i];
        if t.classe != "CDrawTexte" { continue; }
        let a_porteur = !t.elements.is_empty();
        let a_nom = !a_porteur && t.csl1.iter().any(|s| !s.is_empty());
        if a_porteur {
            let rubriques: Vec<Rubrique> = t.elements.iter()
                .filter(|e| !e.nom.is_empty())
                .map(|e| {
                    // taille lue : champ 31 pour un texte fixe (CHAR), champ 34
                    // sinon (VARCHAR) — règle vérifiée sous Wine sur MCD.loo.
                    let taille_lue = if e.type_code == 0 && e.var == 0 { e.taille_fixe } else { e.taille };
                    let (tr, taille) = TypeRubrique::depuis_codes(e.type_code, e.var, taille_lue);
                    let rid = doc.next_id();
                    let mut rub = Rubrique::nouveau(rid, &e.nom, tr, e.flag == 1);
                    if taille.is_some() { rub.taille = taille; }
                    rub.commentaire = e.commentaire.clone();
                    rub.not_null = e.not_null != 0;
                    rub.unique = e.unique != 0;
                    rub.collation = e.collation.clone();
                    rub.nom_logique = e.nom_logique.clone();
                    rub.complement = e.complement.clone();
                    // Les métadonnées custom ne sont présentes que si le
                    // layout v51 a été décodé entièrement.
                    rub.sql_loo = e.sql_loo.clone();
                    // préserve l'élément d'origine (55 champs) pour la réécriture
                    rub.element_loo = Some(e.brut.clone());
                    rub
                })
                .collect();
            if rubriques.is_empty() { continue; }
            match cible {
                Cible::Entite(ie) => doc.entites[ie].rubriques = rubriques,
                Cible::Association(ia) => doc.associations[ia].rubriques = rubriques,
            }
        } else if a_nom {
            let texte = texte_affiche(t);
            match cible {
                Cible::Entite(ie) => {
                    if doc.entites[ie].nom.is_empty() { doc.entites[ie].nom = texte; }
                }
                Cible::Association(ia) => {
                    if doc.associations[ia].nom.is_empty() { doc.associations[ia].nom = texte; }
                }
            }
        }
    }
}

/// Code cardinalité d'une étiquette « 2 » : champ 40 de son élément s'il existe,
/// sinon la forme observée sans élément vaut 2 (0,n).
fn code_carte(t: &Record) -> i32 {
    match t.elements.first() {
        Some(e) => e.card_code,
        None => 2,
    }
}
