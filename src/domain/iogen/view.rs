//! Vues MLD simplifiées utilisées par le rendu canvas.
//! Extrait de domain/iogen.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::Document;
use super::derive::deriver;

/// Vue simplifiée d'une colonne MLD pour le rendu canvas.
#[derive(Clone, Debug)]
pub struct ColonneMldVue {
    pub nom: String,
    pub est_pk: bool,
    pub est_fk: bool,
}

/// Vue simplifiée d'une clé étrangère MLD pour le rendu canvas.
#[derive(Clone, Debug)]
pub struct FkMldVue {
    pub table_ref: String,
}

/// Vue simplifiée d'une table MLD pour le rendu canvas.
#[derive(Clone, Debug)]
pub struct TableMldVue {
    pub nom: String,
    pub colonnes: Vec<ColonneMldVue>,
    pub fks: Vec<FkMldVue>,
}

/// Dérive le MLD et retourne une vue simplifiée pour le rendu canvas.
/// Permet au canvas de dessiner le formalisme MLD (crow's foot) :
/// colonnes PK soulignées, colonnes FK en bleu italique, flèches FK.
pub fn deriver_vue_mld(doc: &Document) -> Vec<TableMldVue> {
    let tables = deriver(doc);
    tables.iter().map(|t| {
        let pk_set: std::collections::HashSet<&str> =
            t.pk.iter().map(|s| s.as_str()).collect();
        TableMldVue {
            nom: t.nom.clone(),
            colonnes: t.cols.iter().map(|c| ColonneMldVue {
                nom: c.nom.clone(),
                est_pk: pk_set.contains(c.nom.as_str()),
                est_fk: c.etrangere,
            }).collect(),
            fks: t.fks.iter().map(|fk| FkMldVue {
                table_ref: fk.table_ref.clone(),
            }).collect(),
        }
    }).collect()
}
