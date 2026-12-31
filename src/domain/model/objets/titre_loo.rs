//! Forme brute d'un titre et de ses trois textes attachés.
//! Responsabilité : porter les charges originales et valider leur envelope
//! structurelle sans reconstituer les champs opaques du format.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Layouts source identiques d'après les Serialize originaux : base 0x1400b2980,
/// texte 0x1400e52c0, éléments 0x1400a6800 et titre 0x1400ef320.
/// La version décrit la source ; le writer produit toujours un document v51.
pub fn version_source_titre_supportee(version: i32) -> bool {
    matches!(version, 47 | 51)
}

/// Couleur de fond portée par la base CDrawObj, distincte du style terminal.
/// La sonde originale after_style observe le mode @+0x06 et le COLORREF @+0x24.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitreFondLoo {
    pub mode: u16,
    pub couleur: i32,
}

impl TitreFondLoo {
    pub fn depuis_corps(corps: &[u8]) -> Option<Self> {
        if corps.len() < 40 {
            return None;
        }
        Some(Self {
            mode: u16::from_le_bytes(corps[6..8].try_into().ok()?),
            couleur: i32::from_le_bytes(corps[36..40].try_into().ok()?),
        })
    }
}

impl Default for TitreFondLoo {
    /// Valeurs du gabarit générique actuel, conservées pour ne pas changer
    /// la sortie des nouveaux titres et des anciens JSON sans ce champ.
    fn default() -> Self {
        Self { mode: 1, couleur: 0x00C0C0C0 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TitreSemanticsLoo {
    pub titre_id: u32,
    pub flags: u16,
    /// Rect normalisé tel que le writer le sérialise : left, top, right, bottom.
    pub rect: [i32; 4],
    pub style: [i32; 8],
    pub texte: String,
    pub fond: TitreFondLoo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TitreOwnerLoo {
    pub id: i32,
    pub corps: Vec<u8>,
    pub block: [i32; 6],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TitreTexteLoo {
    pub id: i32,
    pub corps: Vec<u8>,
    pub block: [i32; 6],
    pub u4dc: u16,
    pub n_elements: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TitreLoo {
    /// Version du layout source (47 ou 51), pas la version du fichier émis.
    pub version: i32,
    pub semantics: TitreSemanticsLoo,
    pub owner: TitreOwnerLoo,
    /// Textes dans l'ordre des slots 0, 1 et 2.
    pub textes: [TitreTexteLoo; 3],
}

fn id_dans_corps(corps: &[u8]) -> Option<i32> {
    if corps.len() < 104 {
        return None;
    }
    Some(i32::from_le_bytes(corps[100..104].try_into().ok()?))
}

fn octets_i32(valeurs: &[i32]) -> Vec<u8> {
    valeurs.iter().flat_map(|v| v.to_le_bytes()).collect()
}

impl TitreLoo {
    /// Valide toute la chaîne avant toute émission. Les ids sont ceux du
    /// source ; le writer les remappera seulement après ce contrôle.
    pub fn valider_structure(&self) -> Result<(), &'static str> {
        if !version_source_titre_supportee(self.version) {
            return Err("layout source du titre non pris en charge");
        }
        if self.owner.corps.len() != 220 {
            return Err("corps de titre incomplet");
        }
        let ids = [
            self.owner.id,
            self.textes[0].id,
            self.textes[1].id,
            self.textes[2].id,
        ];
        let uniques: BTreeSet<i32> = ids.iter().copied().collect();
        if uniques.len() != 4 || uniques.contains(&0) {
            return Err("ids de titre dupliqués ou nuls");
        }
        if self.owner.block != [
            self.textes[0].id, self.textes[1].id, self.textes[2].id, 0, 0, 0,
        ] {
            return Err("slots du propriétaire incohérents");
        }
        if id_dans_corps(&self.owner.corps) != Some(self.owner.id) {
            return Err("id du corps de titre incohérent");
        }
        if self.owner.corps[170..172] != self.semantics.flags.to_le_bytes() {
            return Err("flags de titre incohérents");
        }
        if self.owner.corps[6..8] != self.semantics.fond.mode.to_le_bytes()
            || self.owner.corps[36..40] != self.semantics.fond.couleur.to_le_bytes()
        {
            return Err("fond de titre incohérent");
        }
        let rect = octets_i32(&self.semantics.rect);
        if self.owner.corps[172..188] != rect[..] {
            return Err("rect de titre incohérent");
        }
        let style = octets_i32(&self.semantics.style);
        if self.owner.corps[188..220] != style[..] {
            return Err("style de titre incohérent");
        }

        for (slot, texte) in self.textes.iter().enumerate() {
            if texte.corps.len() < 592 {
                return Err("corps de texte de titre incomplet");
            }
            if texte.n_elements != 0 {
                return Err("éléments de titre non pris en charge");
            }
            if texte.u4dc != slot as u16 {
                return Err("marqueur de slot de titre incohérent");
            }
            if texte.block != [0, 0, 0, 0, 0, self.owner.id] {
                return Err("backlink de texte de titre incohérent");
            }
            if id_dans_corps(&texte.corps) != Some(texte.id) {
                return Err("id de texte de titre incohérent");
            }
        }
        Ok(())
    }
}
