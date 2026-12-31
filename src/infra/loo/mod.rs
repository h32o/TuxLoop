//! infra/loo/ — Parseur du format binaire .loo de Looping 4.1 (version 51).
//! Reconstruit par rétro-ingénierie (voir ../analysis/ et ../scratchpad/spec-*.md).
//!
//! Structure du fichier (little-endian) :
//!   0x0000  4×i32 : aire (10000,10000), fond (0xf0f0f0), grille (10)
//!   0x0010  u16 0, u16 1, i32 0x0080c0c0
//!   0x0018  blob de 2188 octets (version du format = i32 @0 = 51)
//!   0x08a4  4×i32 : 200, 200, 100, 100
//!   0x08b4  u16 0
//!   0x08b6  chaîne BOM du script LDD, puis u16 0 (liste vide),
//!           89 chaînes BOM de paramètres, u16 compteur de la collection
//!   collection : N records CArchive::WriteObject :
//!     [0xFFFF][schéma u16][long u16][nom ASCII]   1re occurrence de classe
//!     [0x8000|n]                                  réutilisation de la classe n
//!     base CDrawObj (170 o) + extras selon la classe
//!   puis, par record dans l'ordre de la liste : un bloc de liaison de 24 o
//!   (6×i32 = ids des objets référencés) + 14 o pour les familles d'arcs.
//!
//! Compteur MFC partagé classes/objets (démarre à 1) : une définition de classe
//! consomme un numéro, l'objet qui suit consomme le suivant. Les ids d'objets
//! (i32 @base+100) sont l'espace d'adressage utilisé par les blocs de liaison.
//!
//! Sémantique des blocs de liaison (6 slots = pointeurs mem +0x148/+0x150/+0x158/
//! +0x360/+0x368/+0x370, vérifiée sur les 161 records de Looping1.loo) :
//!   CDrawEntite/CDrawRelation : slots 1-3 = textes attachés (nom, porteur, vide)
//!   CDrawTexte                : slot 6 = objet parent (entité, relation ou arc)
//!   CDrawArc                  : slots 1-3 = étiquettes, slot 4 ou 5 = arc jumeau,
//!                               slot 6 = objet propriétaire (entité ou relation)
//!   Un lien entité↔association = 2 arcs jumeaux chaînés (slot4/slot5) dont les
//!   propriétaires sont l'entité et l'association ; les cardinalités sont portées
//!   par les étiquettes « 2 » de l'arc dont le jumeau est en slot 5 :
//!   u16 @0x4dc = 1 → extrémité entité (code dans l'élément, champ 40),
//!   u16 @0x4dc = 2 → extrémité association (forme observée : sans élément).
//!   Héritage : le triangle CDrawHeritage est relié au parent par une chaîne
//!   d'arcs CDrawArcHeritage et à chaque enfant par des arcs CDrawArcHeritageUML.

//! Découpage par responsabilité (refactoring SOLID 2026-12-27) :
//! - `reader`   : lecture binaire bas niveau et records bruts
//! - `element`  : réémission d'un élément CUnParametre
//! - `parse`    : construction du document à partir des records
//! - `assemble` : textes, liens, héritages, contraintes et CIF
//! Les API publiques existantes sont ré-exportées à plat.

mod reader;
mod element;
mod parse;
mod assemble;

pub use reader::est_arc;
pub use element::reemet_element;
pub(crate) use element::{extraire_dates_v51, patcher_dates_v51};
#[allow(unused_imports)]
pub use parse::{parse, ParseResult};
