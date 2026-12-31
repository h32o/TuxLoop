//! Normalisation des identifiants et mapping des types vers les SGBD.
//! Extrait de domain/iogen.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::{Cardinalite, Document, ParametresLoo, Rubrique, SgbD};
use super::custom::{type_sql_custom, NB_PARAMS_CUSTOM};
use std::collections::BTreeMap;

pub(crate) const MARQUEUR_CUSTOM_FALLBACK: &str = "/* TUXLOOP_CUSTOM_FALLBACK */";

pub(crate) fn pousse_avertissement(warnings: &mut Vec<String>, message: String) {
    if !warnings.contains(&message) {
        warnings.push(message);
    }
}

pub(crate) fn parametres_custom_fresh(doc: &Document) -> Option<&ParametresLoo> {
    if doc.sgbd != SgbD::Custom {
        return None;
    }
    if let Some(mode) = doc.mode_sgbd_brut() {
        if SgbD::depuis_mode(mode) != Some(SgbD::Custom) {
            return None;
        }
    }
    doc.parametres_loo.as_ref().filter(|params| {
        params.valeurs.len() == NB_PARAMS_CUSTOM
            && params.sgbd_source == doc.sgbd
            && params.script_source == doc.script
    })
}

/// Normalise un nom en identifiant SQL : majuscules, sans accents, `_` ailleurs
pub fn normalise(nom: &str) -> String {
    let sans_accents = nom
        .chars()
        .map(|c| {
            match c {
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'à' | 'â' | 'ä' => 'a',
                'ù' | 'û' | 'ü' => 'u',
                'î' | 'ï' => 'i',
                'ô' | 'ö' => 'o',
                'ç' => 'c',
                c => c,
            }
        })
        .collect::<String>()
        .to_uppercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    sans_accents
}

/// Type SQL selon le type de rubrique et le SGBD cible.
/// Mapping par défaut (Générique) = mapping historique de Looping ;
/// les autres SGBD utilisent les noms de types natifs courants.
fn type_sql_builtin(r: &Rubrique, sgbd: crate::domain::model::SgbD) -> String {
    use crate::domain::model::{SgbD, TypeRubrique};
    let t = r.taille;
    match sgbd {
        SgbD::MySQL | SgbD::MariaDB => match r.type_r {
            TypeRubrique::TexteAsciiVariable => format!("VARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiFixe => format!("CHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiVolumineux => "LONGTEXT".into(),
            TypeRubrique::TexteUnicodeVariable => format!("VARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteUnicodeFixe => format!("CHAR({})", t.unwrap_or(50)),
            TypeRubrique::Binaire => "LONGBLOB".into(),
            TypeRubrique::Entier => "INT".into(),
            TypeRubrique::Compteur => "INT AUTO_INCREMENT".into(),
            TypeRubrique::Decimal => format!("DECIMAL({})", t.unwrap_or(10)),
            TypeRubrique::Reel => "DOUBLE".into(),
            TypeRubrique::Monetaire => format!("DECIMAL({})", t.unwrap_or(15)),
            TypeRubrique::Date => "DATE".into(),
            TypeRubrique::Heure => "TIME".into(),
            TypeRubrique::DateHeure => "DATETIME".into(),
            TypeRubrique::Booleen => "TINYINT(1)".into(),
            TypeRubrique::Xml => "JSON".into(),
        },
        SgbD::PostgreSQL => match r.type_r {
            TypeRubrique::TexteAsciiVariable => format!("VARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiFixe => format!("CHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiVolumineux => "TEXT".into(),
            TypeRubrique::TexteUnicodeVariable => format!("VARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteUnicodeFixe => format!("CHAR({})", t.unwrap_or(50)),
            TypeRubrique::Binaire => "BYTEA".into(),
            TypeRubrique::Entier => "INTEGER".into(),
            TypeRubrique::Compteur => "SERIAL".into(),
            TypeRubrique::Decimal => format!("NUMERIC({})", t.unwrap_or(10)),
            TypeRubrique::Reel => "DOUBLE PRECISION".into(),
            TypeRubrique::Monetaire => format!("NUMERIC({})", t.unwrap_or(15)),
            TypeRubrique::Date => "DATE".into(),
            TypeRubrique::Heure => "TIME".into(),
            TypeRubrique::DateHeure => "TIMESTAMP".into(),
            TypeRubrique::Booleen => "BOOLEAN".into(),
            TypeRubrique::Xml => "XML".into(),
        },
        SgbD::SQLite => match r.type_r {
            TypeRubrique::TexteAsciiVariable | TypeRubrique::TexteAsciiFixe
            | TypeRubrique::TexteAsciiVolumineux | TypeRubrique::TexteUnicodeVariable
            | TypeRubrique::TexteUnicodeFixe => "TEXT".into(),
            TypeRubrique::Binaire => "BLOB".into(),
            TypeRubrique::Entier => "INTEGER".into(),
            TypeRubrique::Compteur => "INTEGER PRIMARY KEY AUTOINCREMENT".into(),
            TypeRubrique::Decimal | TypeRubrique::Reel | TypeRubrique::Monetaire => "REAL".into(),
            TypeRubrique::Date | TypeRubrique::Heure | TypeRubrique::DateHeure => "TEXT".into(),
            TypeRubrique::Booleen => "INTEGER".into(),
            TypeRubrique::Xml => "TEXT".into(),
        },
        SgbD::SqlServer => match r.type_r {
            TypeRubrique::TexteAsciiVariable => format!("VARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiFixe => format!("CHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiVolumineux => "VARCHAR(MAX)".into(),
            TypeRubrique::TexteUnicodeVariable => format!("NVARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteUnicodeFixe => format!("NCHAR({})", t.unwrap_or(50)),
            TypeRubrique::Binaire => "VARBINARY(MAX)".into(),
            TypeRubrique::Entier => "INT".into(),
            TypeRubrique::Compteur => "INT IDENTITY(1,1)".into(),
            TypeRubrique::Decimal => format!("DECIMAL({})", t.unwrap_or(10)),
            TypeRubrique::Reel => "FLOAT".into(),
            TypeRubrique::Monetaire => "MONEY".into(),
            TypeRubrique::Date => "DATE".into(),
            TypeRubrique::Heure => "TIME".into(),
            TypeRubrique::DateHeure => "DATETIME2".into(),
            TypeRubrique::Booleen => "BIT".into(),
            TypeRubrique::Xml => "XML".into(),
        },
        SgbD::Oracle => match r.type_r {
            TypeRubrique::TexteAsciiVariable => format!("VARCHAR2({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiFixe => format!("CHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiVolumineux => "CLOB".into(),
            TypeRubrique::TexteUnicodeVariable => format!("NVARCHAR2({})", t.unwrap_or(50)),
            TypeRubrique::TexteUnicodeFixe => format!("NCHAR({})", t.unwrap_or(50)),
            TypeRubrique::Binaire => "BLOB".into(),
            TypeRubrique::Entier => "NUMBER(10)".into(),
            TypeRubrique::Compteur => "NUMBER(10)".into(),
            TypeRubrique::Decimal => format!("NUMBER({})", t.unwrap_or(10)),
            TypeRubrique::Reel => "BINARY_DOUBLE".into(),
            TypeRubrique::Monetaire => format!("NUMBER({})", t.unwrap_or(15)),
            TypeRubrique::Date => "DATE".into(),
            TypeRubrique::Heure => "DATE".into(),
            TypeRubrique::DateHeure => "TIMESTAMP".into(),
            TypeRubrique::Booleen => "NUMBER(1)".into(),
            TypeRubrique::Xml => "XMLTYPE".into(),
        },
        // Access (mode 0), Générique, Sybase et DB2 utilisent la table
        // historique relevée dans Looping (VARCHAR/INT), pas des noms Access
        // natifs approximatifs.
        SgbD::Access | SgbD::Generique | SgbD::Sybase | SgbD::DB2 => match r.type_r {
            TypeRubrique::TexteAsciiVariable => format!("VARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiFixe => format!("CHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteAsciiVolumineux => "CLOB".into(),
            TypeRubrique::TexteUnicodeVariable => format!("NVARCHAR({})", t.unwrap_or(50)),
            TypeRubrique::TexteUnicodeFixe => format!("NCHAR({})", t.unwrap_or(50)),
            TypeRubrique::Binaire => "BLOB".into(),
            TypeRubrique::Entier => "INT".into(),
            TypeRubrique::Compteur => "INT".into(),
            TypeRubrique::Decimal => format!("DECIMAL({})", t.unwrap_or(10)),
            TypeRubrique::Reel => "FLOAT".into(),
            TypeRubrique::Monetaire => format!("DECIMAL({})", t.unwrap_or(15)),
            TypeRubrique::Date => "DATE".into(),
            TypeRubrique::Heure => "TIME".into(),
            TypeRubrique::DateHeure => "TIMESTAMP".into(),
            TypeRubrique::Booleen => "BOOLEAN".into(),
            TypeRubrique::Xml => "XML".into(),
        },
        SgbD::Custom => MARQUEUR_CUSTOM_FALLBACK.into(),
    }
}

/// Type SQL d'un entier (clés techniques, FK) selon le SGBD cible.
fn type_entier_builtin(sgbd: crate::domain::model::SgbD) -> String {
    match sgbd {
        SgbD::PostgreSQL | SgbD::SQLite => "INTEGER".into(),
        SgbD::Oracle => "NUMBER(10)".into(),
        SgbD::Access | SgbD::Generique | SgbD::MySQL | SgbD::MariaDB
        | SgbD::SqlServer | SgbD::Sybase | SgbD::DB2 => "INT".into(),
        SgbD::Custom => MARQUEUR_CUSTOM_FALLBACK.into(),
    }
}

/// API historique : elle conserve les mappings built-in ci-dessus, dont Access
/// suit les attentes VARCHAR/INT des captures original-runtime. Un appel custom
/// sans document ne peut pas valider les PARAM et reçoit un marqueur explicite.
pub fn type_sql(r: &Rubrique, sgbd: crate::domain::model::SgbD) -> String {
    let mut warnings = Vec::new();
    type_sql_with_warnings(r, sgbd, None, &mut warnings)
}

pub(crate) fn type_sql_with_warnings(
    r: &Rubrique,
    sgbd: SgbD,
    params: Option<&ParametresLoo>,
    warnings: &mut Vec<String>,
) -> String {
    if sgbd != SgbD::Custom {
        return type_sql_builtin(r, sgbd);
    }
    match type_sql_custom(r, params) {
        Ok(sql) => sql,
        Err(raison) => {
            pousse_avertissement(
                warnings,
                format!("rubrique « {} » : {raison} ; export LDD bloqué", r.nom),
            );
            format!("{MARQUEUR_CUSTOM_FALLBACK} {}", type_sql_builtin(r, SgbD::Generique))
        }
    }
}

pub(crate) fn type_entier_with_warnings(
    sgbd: SgbD,
    warnings: &mut Vec<String>,
) -> String {
    if sgbd == SgbD::Custom {
        pousse_avertissement(
            warnings,
            "clé technique : type entier custom indéterminé sans rubrique source ; export LDD bloqué".to_string(),
        );
        return format!("{MARQUEUR_CUSTOM_FALLBACK} INT");
    }
    type_entier_builtin(sgbd)
}

/// Cardinalité max = n ?
pub(crate) fn max_n(c: Cardinalite) -> bool {
    matches!(c, Cardinalite::ZeroN | Cardinalite::UnN)
}

/// Cardinalité min = 1 ?
pub(crate) fn min_un(c: Cardinalite) -> bool {
    matches!(c, Cardinalite::UnUn | Cardinalite::UnN)
}

/// Nom court déduit du nom logique : préfixe avant le premier « _ »
/// (hypothèse déduite de l'échantillon Looping1.loo, un seul point de données).
fn derive_court(nom: &str) -> &str {
    match nom.find('_') {
        Some(i) if i > 0 => &nom[..i],
        _ => nom,
    }
}

/// Noms courts de toutes les tables, avec repli sur le nom complet quand
/// deux tables dériveraient le même nom court (ex. INCIDENT et INCIDENT_ACTION).
pub(crate) fn calculer_courts(noms: &[String]) -> BTreeMap<String, String> {
    let mut compte: BTreeMap<&str, usize> = BTreeMap::new();
    for n in noms {
        *compte.entry(derive_court(n)).or_insert(0) += 1;
    }
    noms
        .iter()
        .map(|n| {
            let d = derive_court(n);
            let court = if compte[d] > 1 { n.clone() } else { d.to_string() };
            (n.clone(), court)
        })
        .collect()
}
