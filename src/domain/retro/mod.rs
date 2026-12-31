//! Rétroconception : reconstruit un MCD à partir d'un script SQL (CREATE TABLE).
//! Analyse les instructions CREATE TABLE, extrait tables/colonnes/clés, puis
//! génère entités, associations et liens dans le document.
//! Découpage par responsabilité (refactoring SOLID 2026-12-27) :
//! - `parser`    : types SQL et analyse CREATE/ALTER TABLE
//! - `construct` : reconstruction des entités, associations et liens
//! - `layout`    : placement par forces
//! - `tests`     : tests de rétroconception

mod parser;
mod construct;
mod layout;
#[cfg(test)]
mod tests;

use crate::domain::model::Document;
#[allow(unused_imports)]
pub use parser::parse_sql;
#[allow(unused_imports)]
pub use construct::construire_document;

/// Point d'entrée : parse le script SQL et construit le document.
pub fn retroconcevoir(script: &str) -> Document {
    let tables = parse_sql(script);
    let mut doc = construire_document(&tables);
    // L'acceptation explicite de l'original conserve le SQL dans doc+0x348.
    doc.script = script.to_owned();
    doc
}
