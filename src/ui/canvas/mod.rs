//! La feuille de dessin MCD : grille, objets, interactions souris (déplacement,
//! création selon l'outil actif, héritage pas-à-pas, tracé libre).
//! Fidèle au rendu de Looping : entités rectangulaires jaunes, associations en
//! ellipses cyan, liens avec cardinalités aux deux bouts, héritages en triangle.
//! Découpage par responsabilité (refactoring SOLID 2026-12-27) :
//! - `geometrie` : rectangles, triangles, formes d'associations et intersections
//! - `ciblage`   : tests de clic et accroche à la grille
//! - `textures`  : chargement et cache des images egui
//! - `trace`     : aperçu et finalisation des tracés multi-clics
//! - `rendu`     : feuille, objets et interactions principales
//! Les API publiques existantes sont ré-exportées à plat.

mod geometrie;
mod ciblage;
mod textures;
mod trace;
mod rendu;

#[allow(unused_imports)]
pub use rendu::{dessine, ResultatCanvas};
