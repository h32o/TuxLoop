//! Modèle de données de Tuxloop.
//! Découpage par responsabilité (refactoring SOLID 2026-12-27) :
//! - `types`     : énumérations métier (types de rubriques, cardinalités…)
//! - `objets`    : objets dessinés (entités, associations, liens, illustrations)
//! - `document`  : agrégat racine et opérations d'édition
//! - `selection` : sélection, presse-papiers, outils
//! Les items sont ré-exportés à plat : les chemins `domain::model::X`
//! existants continuent de fonctionner sans changement.

pub mod types;
pub mod objets;
pub mod document;
pub mod selection;

pub use types::*;
pub use objets::*;
pub use document::*;
pub use selection::*;
