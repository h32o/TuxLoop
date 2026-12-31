//! Chaîne brute d'arcs d'héritage lue dans un fichier .loo.
//! Responsabilité : conserver la structure originale (segments, textes,
//! orientation et slots absents) sans figer les ids ni les propriétaires.

use serde::{Deserialize, Serialize};

/// Propriétaire du champ m370 / bloc[5], résolu vers le modèle lors de la lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArcProprietaireLoo {
    /// Le triangle CDrawHeritage de la chaîne sémantique courante.
    Triangle,
    /// Un triangle identifié dans le modèle, pour une chaîne autonome.
    Heritage(u32),
    /// Une entité du modèle (identifiant Tuxloop, pas l'id .loo).
    Entite(u32),
    /// Un autre record de la même chaîne (parent d'un texte, par exemple).
    Segment(i32),
    /// Référence non résolue ; seule la valeur nulle est réémise telle quelle.
    Inconnu(i32),
}

/// Un record original de la chaîne, dans son ordre de collection MFC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArcRecordLoo {
    pub id: i32,
    pub classe: String,
    /// Corps de phase 1 complet ; l'id à l'offset 100 est patché à l'écriture.
    pub corps: Vec<u8>,
    pub block: [i32; 6],
    pub proprietaire: ArcProprietaireLoo,
    pub sommet: Option<[i32; 2]>,
    pub arc_point: Option<[i32; 2]>,
    /// CRattach original complet ; prioritaire sur arc_point à la réémission.
    #[serde(default)]
    pub arc_extra: Option<[u8; 14]>,
}

/// Chaîne complète : segments et textes, y compris les slots absents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArcChainLoo {
    /// Version du layout binaire ; les corps bruts ne sont rejoués qu'en v51.
    pub version: i32,
    pub records: Vec<ArcRecordLoo>,
    /// Coordonnées connues obsolètes après déplacement ou collage. Ce marqueur
    /// couvre aussi les chaînes sans propriétaire d'héritage direct.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub geometrie_invalidee: bool,
}

/// Vrai seulement si la chaîne ne contient aucune coordonnée absolue connue.
/// Les arcs normaux ont le CRattach `(flag=1, x=0, y=0, z=0)` et les textes
/// sont ancrés (`p458=p45c=0`). Tout layout inconnu ou toute cassure, même en
/// `(0,0)`, fait échouer le test : un déplacement ne doit pas deviner leur sort.
pub fn chaine_geometrie_relative(chain: &ArcChainLoo) -> bool {
    if chain.version != 51 || chain.records.is_empty() {
        return false;
    }
    chain.records.iter().all(|rec| {
        if rec.sommet.is_some() || rec.arc_point.is_some() {
            return false;
        }
        match rec.classe.as_str() {
            "CDrawArcHeritage" | "CDrawArcHeritageUML" => {
                if rec.corps.len() < 186 {
                    return false;
                }
                let Some(extra) = rec.arc_extra else {
                    return false;
                };
                u16::from_le_bytes([extra[0], extra[1]]) == 1
                    && extra[2..].iter().all(|&b| b == 0)
            }
            "CDrawTexte" => {
                if rec.corps.len() < 592 || rec.arc_extra.is_some() {
                    return false;
                }
                let p458 = i32::from_le_bytes(rec.corps[170..174].try_into().unwrap());
                let p45c = i32::from_le_bytes(rec.corps[174..178].try_into().unwrap());
                p458 == 0 && p45c == 0
            }
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(classe: &str, taille: usize) -> ArcRecordLoo {
        ArcRecordLoo {
            id: 1,
            classe: classe.into(),
            corps: vec![0; taille],
            block: [0; 6],
            proprietaire: ArcProprietaireLoo::Inconnu(0),
            sommet: None,
            arc_point: None,
            arc_extra: None,
        }
    }

    #[test]
    fn refuse_les_layouts_tronques_meme_si_les_champs_lus_sont_presents() {
        let mut arc = record("CDrawArcHeritage", 185);
        let mut extra = [0; 14];
        extra[0] = 1;
        arc.arc_extra = Some(extra);
        assert!(!chaine_geometrie_relative(&ArcChainLoo {
            version: 51,
            records: vec![arc.clone()],
            geometrie_invalidee: false,
        }));
        arc.corps.resize(186, 0);
        assert!(chaine_geometrie_relative(&ArcChainLoo {
            version: 51,
            records: vec![arc],
            geometrie_invalidee: false,
        }));

        let texte = record("CDrawTexte", 591);
        assert!(!chaine_geometrie_relative(&ArcChainLoo {
            version: 51,
            records: vec![texte.clone()],
            geometrie_invalidee: false,
        }));
        let mut texte = texte;
        texte.corps.resize(592, 0);
        assert!(chaine_geometrie_relative(&ArcChainLoo {
            version: 51,
            records: vec![texte],
            geometrie_invalidee: false,
        }));
    }
}
