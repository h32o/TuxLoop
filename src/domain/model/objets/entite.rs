//! Entité : boîte à en-tête, rubriques et géométrie d'affichage.

use serde::{Deserialize, Serialize};
use super::rubrique::Rubrique;
use super::boite::Boite;
use super::uml::UmlLoo;
use super::textes::TextesObjetLoo;

/// Une entité — boîte blanche à en-tête gras
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entite {
    pub id: u32,
    pub nom: String,
    /// Commentaire du texte slot 2, une entrée de CStringList par ligne.
    #[serde(default)]
    pub commentaire: String,
    pub x: f32,
    pub y: f32,
    #[serde(default = "default_largeur")]
    pub largeur: f32,
    /// Hauteur extérieure lue dans le rectangle .loo. Préservée tant que les
    /// rubriques ne sont pas structurellement modifiées.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hauteur_stockee: Option<i32>,
    /// Présence et propriétaire d'une boîte `CDrawEntiteUML` dans le fichier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uml_loo: Option<UmlLoo>,
    /// CStringList 1 du troisième texte ordinaire : distingue `[]` de `[""]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot2_csl1_loo: Option<Vec<String>>,
    /// Forme complète des textes slots 0 et 2 tant que nom/commentaire sont inchangés.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub textes_loo: Option<TextesObjetLoo>,
    pub rubriques: Vec<Rubrique>,
}

fn default_largeur() -> f32 { 150.0 }

impl Entite {
    /// Largeur minimale d'affichage : le nom et la colonne « type » doivent
    /// tenir (comme Looping) — plancher de 82 (observé sur MCD.loo original).
    pub fn largeur_min(&self, voir_types: bool) -> f32 {
        let mut besoin = self.nom.chars().count() as f32 * 7.5 + 20.0;
        for r in &self.rubriques {
            let t = if voir_types { r.type_r.affiche_court(r.taille) } else { String::new() };
            let n = r.nom.chars().count() as f32 * 6.5 + if r.identifiant { 14.0 } else { 0.0 };
            besoin = besoin.max(n + t.chars().count() as f32 * 6.0 + 24.0);
        }
        82.0_f32.max(besoin)
    }

    /// Hauteur extérieure partagée par l'écriture, le rendu et le hit-testing.
    /// Le repli ne concerne que les entités nouvelles ou dont les rubriques ont
    /// été structurellement modifiées ; il ne remplace jamais une hauteur lue.
    pub fn hauteur_externe(&self) -> i32 {
        self.hauteur_stockee.unwrap_or_else(|| {
            let n = self.rubriques.len().max(1) as i32;
            60 + (n - 1) * 17
        })
    }

    /// Oublie la hauteur lue après ajout ou suppression d'une rubrique.
    pub fn invalider_hauteur_stockee(&mut self) {
        self.hauteur_stockee = None;
    }

    /// Boîte affichée sur la feuille. `voir_rubriques` faux replie seulement la
    /// vue ; cela ne modifie ni la hauteur stockée ni sa sérialisation.
    pub fn boite(&self, voir_types: bool, voir_rubriques: bool) -> Boite {
        let h = if voir_rubriques {
            self.hauteur_externe() as f32
        } else {
            26.0
        };
        let l = self.largeur.max(self.largeur_min(voir_types));
        Boite { x: self.x, y: self.y, l, h }
    }
}
