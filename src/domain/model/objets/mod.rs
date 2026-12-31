//! Objets du modèle : rubriques, entités, associations, liens, héritages,
//! illustrations et boîtes englobantes. Responsabilité : structure des objets
//! dessinés et leur géométrie de base.
//! Extrait de model.rs le 2026-12-27 (refactoring SOLID), puis découpé par
//! type le 2026-12-27 : chaque module ci-dessous porte une responsabilité,
//! les items sont ré-exportés à plat pour préserver les chemins existants
//! `domain::model::objets::X` et `domain::model::X`.

pub mod rubrique;
pub mod uml;
pub mod textes;
pub mod contrainte_texte;
pub mod contrainte_arc;
pub mod contrainte_rect;
pub mod titre_loo;
pub mod entite;
pub mod association;
pub mod liens;
pub mod regular_link;
pub mod heritage;
pub mod heritage_semantics;
pub mod heritage_slot1;
pub mod heritage_rect;
pub mod heritage_arc;
pub mod cif;
pub mod illustration;
pub mod illustration_texte;
pub mod boite;

pub use rubrique::*;
pub use uml::*;
pub use textes::*;
pub use contrainte_texte::*;
pub use contrainte_arc::*;
pub use contrainte_rect::*;
pub use titre_loo::*;
pub use entite::*;
pub use association::*;
pub use liens::*;
pub use regular_link::*;
pub use heritage::*;
pub use heritage_semantics::*;
pub use heritage_slot1::*;
pub use heritage_rect::*;
pub use heritage_arc::*;
pub use cif::*;
pub use illustration::*;
pub use illustration_texte::*;
pub use boite::Boite;
pub(crate) use boite::englobe_opt;
