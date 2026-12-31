//! Illustrations décoratives : textes, traits, images, contraintes, CIF.

use serde::{Deserialize, Serialize};
use super::boite::Boite;
use super::cif::CifLien;
use super::contrainte_arc::ContrainteArcsLoo;
use super::contrainte_rect::ContrainteRectLoo;
use super::contrainte_texte::TextesContrainteLoo;
use super::illustration_texte::SommetTextesLoo;
use super::titre_loo::{TitreFondLoo, TitreLoo};

/// Illustrations décoratives
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Illustration {
    Texte { id: u32, x: f32, y: f32, texte: String },
    /// Polyligne décorative : 2 points = segment simple. Le format .loo de
    /// l'original stocke une chaîne de records CDrawTrait (un sommet chacun,
    /// chaînés par m360/m368) — vérifié par rétro-ingénierie sous Wine.
    Ligne { id: u32, points: Vec<[f32; 2]>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        textes_attaches: Vec<SommetTextesLoo> },
    /// Polyligne avec pointe de flèche au dernier sommet (chaîne CDrawFleche ;
    /// l'original ne dessine qu'une pointe, à la fin de la chaîne).
    Fleche { id: u32, points: Vec<[f32; 2]>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        textes_attaches: Vec<SommetTextesLoo> },
    Rectangle { id: u32, x1: f32, y1: f32, x2: f32, y2: f32 },
    Ellipse { id: u32, x1: f32, y1: f32, x2: f32, y2: f32 },
    Crayon { id: u32, points: Vec<[f32; 2]>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        textes_attaches: Vec<SommetTextesLoo> },
    /// Image insérée (CDrawImage) : rect d'affichage + chemin du fichier.
    /// L'original ne stocke PAS les données de l'image dans le .loo — seulement
    /// le chemin ; l'image est rechargée depuis le disque à l'ouverture
    /// (vérifié par REA : plus grande plage non-nulle du fichier = 16 octets).
    Image { id: u32, x1: f32, y1: f32, x2: f32, y2: f32, chemin: String },
    /// Professeur / annotation decorative (CDrawProf) : rect d'affichage + point d'ancrage.
    /// Format REA (désassemblage Serialize 0x1400d5d60 + sonde Wine p9_multi.loo) :
    /// u16 + rect 4×i32 (@+0x390) + point 2×i32 (@+0x3b0) + style1 i32 (@+0x3b8)
    /// + style2 i32 (@+0x3bc, v≥27) = 34 o.
    /// `style1` sélectionne l'image (0=prof.png/rsrc327, 1=prof2.png/rsrc328)
    /// et le côté de départ de la flèche (0=gauche, 1=droite).
    /// REA 2026-12-27 : scratchpad/rea-prof-findings.md.
    Prof { id: u32, x1: f32, y1: f32, x2: f32, y2: f32, px: f32, py: f32,
        #[serde(default)] style1: i32 },
    /// Règle de gestion (CDrawRegle) : rect d'affichage (l,t,r,b).
    /// Format REA (désassemblage Serialize 0x1400d8710 + sonde Wine) :
    /// u16 flag + rect 4×i32 (@+0x390) + 3×i32 (@+0x3a0/3a4/3a8) = 30 o.
    Regle { id: u32, x1: f32, y1: f32, x2: f32, y2: f32 },
    /// Titre / zone de texte (CDrawTitre) : rect d'affichage + texte + style.
    /// Format REA (désassemblage Serialize 0x1400ef320 + sonde Wine p9_titre.loo) :
    /// u16 flags (@+0x390) + rect 4×i32 (@+0x394) + 8×i32 style (@+0x3a4..+0x3c0) = 50 o.
    /// Le texte est dans les CDrawTexte attachés (block[0..3]).
    /// `style` = les 8×i32 bruts (@+0x3a4..+0x3c0) : contour, fond, alignement, couleurs.
    /// Observé sur sonde : (1, 0, 1, 5, 0xC0C0C0, 1, 1, 1).
    /// `fond` = mode @+0x06 et COLORREF @+0x24 de la base CDrawObj ; la sonde
    /// original after_style les distingue du style terminal ci-dessus.
    /// `titre_loo` conserve le propriétaire et les trois textes tant que tous
    /// les champs du modèle sont inchangés ; sinon repli générique.
    Titre { id: u32, x1: f32, y1: f32, x2: f32, y2: f32, texte: String,
        #[serde(default = "default_titre_style")] style: [i32; 8],
        #[serde(default = "default_titre_flags")] flags: u16,
        #[serde(default)] fond: TitreFondLoo,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        titre_loo: Option<TitreLoo> },
    /// Contrainte d'intégrité (CDrawContrainte) : position, type, liens et RECT.
    /// Format REA (désassemblage Serialize 0x1400bd8b0 + sonde Wine) :
    /// u16 + position 2×i32 (@+0x3d8) + i32 rayon (@+0x3e0)
    /// + RECT 4×i32 (@+0x3e4) = left, top, right, bottom = 30 o.
    /// Types de la boîte de dialogue original : Exclusivité, Totalité, Partition,
    /// Simultanéité, Inclusion.
    /// `type_contrainte` = code 0-4 stocké dans le champ 51 (m110) de l'élément
    /// du CDrawTexte slot 1 attaché (vérifié sur sonde Wine p9_multi.loo) :
    /// 0=Exclusivité(X), 1=Totalité(T), 2=Partition(P), 3=Simultanéité(S), 4=Inclusion(I).
    /// `rayon` = rayon du cercle (@+0x3e0 du CDrawContrainte, 18 ou 23 observé).
    /// `script_sql` = CStringList 2 du texte slot 1, jointe par « \n ».
    /// `textes_loo` conserve les formes originales tant que leurs valeurs
    /// sémantiques (nom, commentaire, script SQL, type) sont inchangées.
    /// `arcs_loo` conserve les paires d'arcs tant que la contrainte et ses
    /// cibles typées, dans l'ordre, sont inchangées.
    /// `rect_loo` conserve le RECT v51 tant que la sémantique hors position est
    /// inchangée ; un déplacement translate les quatre coordonnées.
    /// `liens` = ids modèle des entités/associations reliées par des CDrawArcContrainte.
    Contrainte { id: u32, x: f32, y: f32, rayon: i32, type_contrainte: i32,
        #[serde(default)] nom: String,
        #[serde(default)] commentaire: String,
        #[serde(default)] script_sql: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        textes_loo: Option<TextesContrainteLoo>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        arcs_loo: Option<ContrainteArcsLoo>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rect_loo: Option<ContrainteRectLoo>,
        #[serde(default)] liens: Vec<u32> },
    /// CIF — Contrainte d'Intégration Fonctionnelle (CDrawCif + CDrawArcCif).
    /// Feature DISTINCTE de Contrainte (CDrawContrainte) : cible les entités ET
    /// les associations (multicible), dialogue DIALOG_178.
    /// Format REA (désassemblage 0x1400b8b00 + mcd_ligue_football.loo) :
    /// u16 + centre 2×i32 (@+0x390) + rayon i32 (@+0x398, =20) +
    /// rect 4×i32 (@+0x39c) + flag i32 (@+0x3ac) + flag i32 (@+0x3b0) = 38 o.
    /// Le type (X/T/P/S/I) est dans le champ 51 (m110) de l'élément genre 0
    /// du CDrawTexte slot 1 (block[1]). Les liens sont des chaînes de 2 arcs
    /// CDrawArcCif avec marqueur genre 4 (champ 51=type, champ 52=rôle:
    /// 1=entité, 0=association).
    /// REA 2026-12-27 : scratchpad/rea-cif-findings.md.
    Cif { id: u32, x: f32, y: f32, rayon: i32, type_cif: i32,
        #[serde(default)] nom: String,
        #[serde(default)] commentaire: String,
        #[serde(default)] liens: Vec<CifLien> },
}

impl Illustration {
    pub fn id(&self) -> u32 {
        match self {
            Self::Texte { id, .. }
            | Self::Ligne { id, .. }
            | Self::Fleche { id, .. }
            | Self::Rectangle { id, .. }
            | Self::Ellipse { id, .. }
            | Self::Crayon { id, .. }
            | Self::Image { id, .. }
            | Self::Prof { id, .. }
            | Self::Regle { id, .. }
            | Self::Titre { id, .. }
            | Self::Contrainte { id, .. }
            | Self::Cif { id, .. } => *id,
        }
    }

    /// Boîte englobante en coordonnées document
    pub fn boite(&self) -> Boite {
        match self {
            Self::Texte { x, y, texte, .. } => Boite {
                x: *x,
                y: *y,
                l: (texte.chars().count() as f32 * 7.0).max(10.0),
                h: 16.0,
            },
            Self::Rectangle { x1, y1, x2, y2, .. }
            | Self::Ellipse { x1, y1, x2, y2, .. }
            | Self::Image { x1, y1, x2, y2, .. }
            | Self::Prof { x1, y1, x2, y2, .. }
            | Self::Regle { x1, y1, x2, y2, .. }
            | Self::Titre { x1, y1, x2, y2, .. } => Boite {
                x: x1.min(*x2),
                y: y1.min(*y2),
                l: (x2 - x1).abs().max(4.0),
                h: (y2 - y1).abs().max(4.0),
            },
            Self::Contrainte { x, y, rayon, .. }
            | Self::Cif { x, y, rayon, .. } => {
                let r = (*rayon as f32).max(8.0);
                Boite {
                    x: *x - r,
                    y: *y - r,
                    l: r * 2.0,
                    h: r * 2.0,
                }
            }
            Self::Ligne { points, .. } | Self::Fleche { points, .. } | Self::Crayon { points, .. } => {
                if points.is_empty() {
                    return Boite { x: 0.0, y: 0.0, l: 4.0, h: 4.0 };
                }
                let mut x0 = f32::INFINITY;
                let mut y0 = f32::INFINITY;
                let mut x1 = f32::NEG_INFINITY;
                let mut y1 = f32::NEG_INFINITY;
                for p in points {
                    x0 = x0.min(p[0]);
                    y0 = y0.min(p[1]);
                    x1 = x1.max(p[0]);
                    y1 = y1.max(p[1]);
                }
                Boite { x: x0, y: y0, l: (x1 - x0).max(4.0), h: (y1 - y0).max(4.0) }
            }
        }
    }
}

/// Libellé court d'un type de contrainte d'intégrité (CDrawContrainte).
/// Les 5 types de la boîte de dialogue original : Exclusivité (X), Totalité (T),
/// Libellé du type de contrainte CIF (inter-associations).
/// Code stocké dans le champ 51 (m110) de l'élément du CDrawTexte slot 1.
/// Vérifié sur sonde Wine p9_multi.loo (commentaires ZZTYPE_*) ET sur le
/// rendu de l'original Looping ouvrant un fichier réécrit par le port :
/// 0=Exclusivité(X), 1=Totalité(T), 2=Partition(XT), 3=Simultanéité(S), 4=Inclusion(I).
/// Le libellé du cercle pour Partition est « XT » (Exclusion+Totalité),
/// pas « P » — le « P » est le libellé de la boîte de dialogue.
/// Correspond à l'ordre des boutons radio de la boîte « Type de contrainte ».
pub fn label_type_contrainte(type_code: i32) -> &'static str {
    match type_code {
        0 => "X",   // Exclusivité
        1 => "T",   // Totalité
        2 => "XT",  // Partition (Exclusion+Totalité)
        3 => "S",   // Simultanéité
        4 => "I",   // Inclusion
        _ => "?",
    }
}

/// Rayon du cercle de contrainte adapté au libellé.
/// Observé sur sonde Wine p9_multi.loo : 18 pour les libellés 1 caractère
/// (X, T, S, I), 23 pour « XT » (Partition, 2 caractères).
pub fn rayon_type_contrainte(type_code: i32) -> i32 {
    match type_code {
        2 => 23, // « XT » — 2 caractères
        _ => 18, // libellés 1 caractère
    }
}

/// Flags par défaut d'un Titre (valeur observée sur sonde Wine p9_titre.loo).
pub fn default_titre_flags() -> u16 {
    6
}

/// Style par défaut d'un Titre (valeurs observées sur sonde Wine p9_titre.loo).
pub fn default_titre_style() -> [i32; 8] {
    [1, 0, 1, 5, 0x00C0C0C0u32 as i32, 1, 1, 1]
}
