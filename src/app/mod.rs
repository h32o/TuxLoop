//! app/ — État global de l'éditeur et application eframe.
//! L'état ne contient que des données ; la logique de dessin est dans ui/.
//! Découpage par responsabilité (refactoring SOLID 2026-12-27) :
//! - `etat`       : état courant de l'éditeur et mode de glisser
//! - `impression` : formats, orientation et but des captures
//! - `onglets`    : état sauvegardé des onglets documents
//! - `application`: commande de l'application, documents et exports
//! - `update`     : implémentation eframe et boîtes de dialogue
//! Les API publiques existantes sont ré-exportées à plat.

mod etat;
mod impression;
mod onglets;
mod application;
mod update;

#[allow(unused_imports)]
pub use etat::{Etat, ModeGlisser};
#[allow(unused_imports)]
pub use impression::{PrintPageSize, PrintOrientation};
#[allow(unused_imports)]
pub use onglets::TabSlot;
#[allow(unused_imports)]
pub use application::TuxloopApp;
