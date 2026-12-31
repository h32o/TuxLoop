//! Rubrique : champ d'entité ou d'association (nom, type, contraintes).

use serde::{Deserialize, Serialize};
use crate::domain::model::types::TypeRubrique;

/// Opération structurelle à répercuter sur l'autre représentation UML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationRubrique {
    Ajout,
    Suppression(usize),
}

/// Champs SQL bruts d'une rubrique v51, nommés d'après leurs offsets dans
/// l'objet CUnParametre original. Ils sont nécessaires au formateur custom :
/// le TypeRubrique simplifié ne conserve pas les sélecteurs ni les deux
/// composants décimaux de l'original.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RubriqueSqlLoo {
    pub m20: i32,
    pub m24: i32,
    pub m28: i32,
    pub m2c: i32,
    pub m30: i32,
    pub m34: i32,
    pub m38: i32,
    /// Champ 54 : complément de type avec séparateur `#`.
    pub m40: String,
    /// Champs 6, 7 et 8 : collations des trois familles de texte.
    pub m48: String,
    pub m50: String,
    pub m58: String,
    pub m60: i32,
    pub m64: i32,
    pub m68: i32,
    pub m6c: i32,
    pub m70: i32,
    pub m74: i32,
    pub m78: i32,
    pub m7c: i32,
    pub m80: i32,
}

/// Une rubrique (champ d'entité ou d'association)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rubrique {
    pub id: u32,
    pub nom: String,
    #[serde(rename = "type")]
    pub type_r: TypeRubrique,
    pub taille: Option<u32>,
    pub identifiant: bool,
    /// Commentaire de la rubrique (champ 47 de l'élément CUnParametre,
    /// mem 0xf8 — cartographié sous Wine avec la sonde `ZZCOMMENT123`).
    #[serde(default)]
    pub commentaire: String,
    /// Case « NOT NULL » de la boîte rubrique (champ 22, mem 0x88 — sonde Wine :
    /// coché → 1 ; les clés sont NOT NULL implicitement, l'original coche la
    /// case automatiquement avec « Identifiant »).
    #[serde(default)]
    pub not_null: bool,
    /// Case « UNIQUE » de la boîte rubrique (champ 23, mem 0x8c — sonde Wine :
    /// coché → 1).
    #[serde(default)]
    pub unique: bool,
    /// « Nom logique » de la boîte rubrique (champ 10, mem 0x18 — sonde Wine
    /// `ZZLOGICAL`). N'affecte pas le nom SQL (qui vient du nom).
    #[serde(default)]
    pub nom_logique: String,
    /// « Collation » de la boîte rubrique (champ 6, mem 0x48 — sonde Wine
    /// `ZZCOLL`).
    #[serde(default)]
    pub collation: String,
    /// « Complément » de la boîte rubrique (champ 11, mem 0x118 — sonde Wine
    /// `ZZCOMP`).
    #[serde(default)]
    pub complement: String,
    /// Élément CUnParametre d'origine (sérialisation brute des 55 champs lue
    /// dans le .loo), préservé pour ne pas perdre à la réécriture les champs
    /// que le port ne connaît pas encore (commentaire, index, dates OLE…).
    /// None pour une rubrique créée dans le port (gabarit utilisé à l'écriture).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element_loo: Option<Vec<u8>>,
    /// Métadonnées SQL capturées uniquement depuis un élément v51 complet.
    /// None pour une rubrique nouvelle ou un layout ancien non validé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sql_loo: Option<RubriqueSqlLoo>,
}

impl Rubrique {
    /// Invalide uniquement les métadonnées du formateur custom. Les octets
    /// originaux restent disponibles pour la préservation des autres champs.
    pub fn invalider_sql_loo(&mut self) {
        self.sql_loo = None;
    }

    /// Vrai seulement si le brut v51 est présent et décrit encore le type,
    /// la taille et la collation sémantiques courants.
    pub fn sql_loo_est_frais(&self) -> bool {
        if self.element_loo.is_none() {
            return false;
        }
        let Some(m) = self.sql_loo.as_ref() else {
            return false;
        };
        let taille_brute = if m.m20 == 0 && m.m24 == 0 { m.m64 } else { m.m70 };
        let (type_attendu, taille_attendue) =
            TypeRubrique::depuis_codes(m.m20, m.m24, taille_brute);
        if type_attendu != self.type_r {
            return false;
        }
        if self.type_r.avec_taille() && self.taille != taille_attendue {
            return false;
        }
        self.collation == m.m48
    }

    pub fn nouveau(id: u32, nom: &str, type_r: TypeRubrique, identifiant: bool) -> Self {
        Self {
            id,
            nom: nom.into(),
            type_r,
            taille: type_r.taille_defaut(),
            identifiant,
            commentaire: String::new(),
            not_null: false,
            unique: false,
            nom_logique: String::new(),
            collation: String::new(),
            complement: String::new(),
            element_loo: None,
            sql_loo: None,
        }
    }
}
