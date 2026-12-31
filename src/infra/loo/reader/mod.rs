//! Lecture binaire bas niveau du format .loo : curseur Reader, layouts des
//! éléments, records bruts et décodage du corps de chaque classe MFC.
//! Extrait de infra/loo.rs le 2026-12-27 (refactoring SOLID).

mod cursor;
mod elements;
mod record;

pub(crate) use cursor::Reader;
pub(crate) use elements::{F, ELEM_FIELDS_V51};
pub(crate) use record::{Record, parse_corps};
pub use record::est_arc;
