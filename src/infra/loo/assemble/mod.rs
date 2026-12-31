//! Assemblage des relations entre records bruts et objets du document :
//! textes attachés, liens entité-association, héritages, contraintes et CIF.
//! Extrait de infra/loo.rs le 2026-12-27 (refactoring SOLID).

mod textes;
mod contrainte_textes;
mod contrainte_arcs;
mod contrainte_rect;
mod titre;
mod liens;
mod regular_chain;
mod heritages;
mod heritage_slot1;
mod heritage_rect;
mod heritage_arcs;
mod contraintes;
mod cif;

pub(crate) use textes::{
    texte_affiche, Cible, attache_textes, capture_slot2_csl1_vide, capture_textes_objet,
};
pub(crate) use contrainte_textes::capture_textes_contrainte;
pub(crate) use contrainte_arcs::assemble_contrainte_arcs;
pub(crate) use contrainte_rect::capture_rect_contrainte;
pub(crate) use titre::capture_titre;
pub(crate) use liens::assemble_liens;
pub(crate) use heritages::assemble_heritages;
pub(crate) use heritage_arcs::assemble_chaines_uml;
pub(crate) use contraintes::assemble_contrainte_liens;
pub(crate) use cif::assemble_cif_liens;
