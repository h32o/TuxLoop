//! Formateur borné des types SQL des SGBD personnalisés (mode original 0x14).
//! Les sélecteurs et les offsets viennent de la trace machine de Looping 4.1 ;
//! ce module ne déduit jamais une valeur absente depuis un autre SGBD.

use crate::domain::model::{ParametresLoo, Rubrique, RubriqueSqlLoo};

pub(crate) const NB_PARAMS_CUSTOM: usize = 89;
const TAILLE_MAX_TEMPLATE: usize = 1_000_000;
const TAILLE_MAX_SORTIE: usize = 4_000_000;

#[derive(Debug, Clone, Copy)]
enum Bras {
    Direct(usize),
    Helper {
        index: usize,
        premier: i32,
        second: Option<i32>,
    },
    Override,
}

fn selecteur_inconnu(m: &RubriqueSqlLoo) -> String {
    format!(
        "sélecteur custom non pris en charge (+0x20={}, +0x24={}, +0x28={}, +0x2c={}, +0x30={}, +0x34={}, +0x38={}, +0x60={})",
        m.m20, m.m24, m.m28, m.m2c, m.m30, m.m34, m.m38, m.m60
    )
}

fn bras(m: &RubriqueSqlLoo, param_3: i32) -> Result<Bras, String> {
    match m.m20 {
        0 => match (m.m28, m.m24) {
            (0, 1) => Ok(Bras::Helper { index: 1, premier: m.m70, second: None }),
            (1, 1) => Ok(Bras::Helper { index: 2, premier: m.m74, second: None }),
            (2, 1) => Ok(Bras::Helper { index: 3, premier: m.m78, second: None }),
            (0, 0) => Ok(Bras::Helper { index: 4, premier: m.m64, second: None }),
            (1, 0) => Ok(Bras::Helper { index: 5, premier: m.m68, second: None }),
            (2, 0) => Ok(Bras::Helper { index: 6, premier: m.m6c, second: None }),
            (0, 2) => Ok(Bras::Direct(7)),
            (1, 2) => Ok(Bras::Direct(8)),
            (2, 2) => Ok(Bras::Direct(9)),
            _ => Err(selecteur_inconnu(m)),
        },
        1 => match m.m2c {
            0 => match m.m30 {
                0 => Ok(Bras::Direct(10)),
                1 => Ok(Bras::Direct(11)),
                2 => Ok(Bras::Direct(12)),
                3 => Ok(Bras::Direct(13)),
                _ => Err(selecteur_inconnu(m)),
            },
            1 => Ok(Bras::Helper { index: 14, premier: m.m7c, second: Some(m.m80) }),
            2 => match m.m34 {
                0 => Ok(Bras::Direct(15)),
                1 => Ok(Bras::Direct(16)),
                _ => Err(selecteur_inconnu(m)),
            },
            3 => Ok(Bras::Direct(17)),
            4 => Ok(Bras::Direct(if param_3 == 0 { 18 } else { 19 })),
            _ => Err(selecteur_inconnu(m)),
        },
        2 => match m.m38 {
            0 => Ok(Bras::Direct(20)),
            1 => Ok(Bras::Direct(21)),
            2 if m.m60 == 0 => Ok(Bras::Direct(22)),
            2 => Ok(Bras::Direct(23)),
            _ => Err(selecteur_inconnu(m)),
        },
        3 => Ok(Bras::Direct(24)),
        4 => Ok(Bras::Override),
        5 => Ok(Bras::Direct(25)),
        6 => Ok(Bras::Direct(27)),
        7 => Ok(Bras::Direct(26)),
        _ => Err(selecteur_inconnu(m)),
    }
}

fn decimal_ou_question(valeur: i32) -> String {
    if valeur == -1 { "?".to_string() } else { valeur.to_string() }
}

fn remplace_premier_question(texte: &mut String, remplacement: &str) {
    if let Some(position) = texte.find('?') {
        texte.replace_range(position..position + 1, remplacement);
    }
}

fn strip_annotations(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    let mut caracteres = texte.chars().peekable();
    while let Some(c) = caracteres.next() {
        if c == '\\' {
            while caracteres.peek().map(|d| d.is_ascii_digit()).unwrap_or(false) {
                caracteres.next();
            }
        } else {
            sortie.push(c);
        }
    }
    sortie
}

/// Reproduit FUN_1400a7db0 pour les bras qui l'appellent. En particulier,
/// le second remplacement recherche depuis le début de la chaîne courante.
fn helper(template: &str, premier: i32, second: Option<i32>) -> String {
    let arg4 = decimal_ou_question(premier);
    let arg5 = second.map(decimal_ou_question).unwrap_or_default();
    let mut texte = template.replace("??", "?");
    remplace_premier_question(&mut texte, &arg4);
    if !arg5.is_empty() {
        remplace_premier_question(&mut texte, &arg5);
    }
    texte = texte.replace('?', "");
    strip_annotations(&texte)
}

fn override_hash(m: &RubriqueSqlLoo, param_3: i32) -> String {
    let source = &m.m40;
    let Some(position) = source.find('#') else {
        return source.clone();
    };
    let (gauche, droite_with_hash) = source.split_at(position);
    let droite = &droite_with_hash[1..];
    let choisi = if param_3 == 0 { gauche } else { droite };
    choisi.trim_matches(' ').to_string()
}

fn collation_pour(index: usize, m: &RubriqueSqlLoo) -> Option<&str> {
    match index {
        1 | 2 => Some(&m.m48),
        4 | 5 => Some(&m.m50),
        7 | 8 => Some(&m.m58),
        _ => None,
    }
}

fn verifie_taille(texte: &str) -> Result<(), String> {
    if texte.len() > TAILLE_MAX_SORTIE {
        Err(format!("sortie custom trop grande ({} octets)", texte.len()))
    } else {
        Ok(())
    }
}

/// Formate un type à partir des métadonnées v51 et des 89 PARAM recent.
/// `param_3` vaut zéro dans l'appel LDD connu ; il reste paramétrable pour
/// couvrir les deux branches P18/P19 et gauche/droite du séparateur `#`.
pub(crate) fn formater_metadata(
    m: &RubriqueSqlLoo,
    valeurs: &[String],
    param_3: i32,
) -> Result<String, String> {
    if valeurs.len() != NB_PARAMS_CUSTOM {
        return Err(format!(
            "paramètres custom incomplets : {} valeurs au lieu de {NB_PARAMS_CUSTOM}",
            valeurs.len()
        ));
    }
    let bras = bras(m, param_3)?;
    let (mut sortie, index) = match bras {
        Bras::Direct(index) => {
            let template = &valeurs[index];
            if template.len() > TAILLE_MAX_TEMPLATE {
                return Err(format!("PARAM {index} trop grand ({} octets)", template.len()));
            }
            (template.clone(), Some(index))
        }
        Bras::Helper { index, premier, second } => {
            let template = &valeurs[index];
            if template.len() > TAILLE_MAX_TEMPLATE {
                return Err(format!("PARAM {index} trop grand ({} octets)", template.len()));
            }
            (helper(template, premier, second), Some(index))
        }
        Bras::Override => (override_hash(m, param_3), None),
    };
    if let Some(collation) = index.and_then(|i| collation_pour(i, m)) {
        if !collation.is_empty() {
            sortie.push_str(" COLLATE ");
            sortie.push_str(collation);
        }
    }
    verifie_taille(&sortie)?;
    Ok(sortie)
}

/// Point d'entrée pour une rubrique du document. Les paramètres doivent avoir
/// été validés comme frais par l'appelant (script et SGBD source compris).
pub(crate) fn type_sql_custom(
    r: &Rubrique,
    params: Option<&ParametresLoo>,
) -> Result<String, String> {
    let Some(m) = r.sql_loo.as_ref() else {
        return Err("métadonnées SQL v51 absentes".to_string());
    };
    if r.element_loo.is_none() {
        return Err("élément .loo brut absent : métadonnées custom non réutilisables".to_string());
    }
    if !r.sql_loo_est_frais() {
        return Err("métadonnées SQL obsolètes après modification du type, de la taille ou de la collation".to_string());
    }
    let Some(params) = params else {
        return Err("paramètres custom absents ou obsolètes".to_string());
    };
    formater_metadata(m, &params.valeurs, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{SgbD, TypeRubrique};

    fn params() -> ParametresLoo {
        ParametresLoo {
            liste: Vec::new(),
            valeurs: (0..NB_PARAMS_CUSTOM).map(|i| format!("P{i}")).collect(),
            script_source: String::new(),
            sgbd_source: SgbD::Custom,
        }
    }

    fn assert_param(m: RubriqueSqlLoo, index: usize, param_3: i32) {
        let params = params();
        assert_eq!(
            formater_metadata(&m, &params.valeurs, param_3).unwrap(),
            format!("P{index}")
        );
    }

    #[test]
    fn tous_les_bras_selecteurs_sont_couverts() {
        assert_param(RubriqueSqlLoo { m20: 0, m28: 0, m24: 1, ..Default::default() }, 1, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 1, m24: 1, ..Default::default() }, 2, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 2, m24: 1, ..Default::default() }, 3, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 0, m24: 0, ..Default::default() }, 4, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 1, m24: 0, ..Default::default() }, 5, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 2, m24: 0, ..Default::default() }, 6, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 0, m24: 2, ..Default::default() }, 7, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 1, m24: 2, ..Default::default() }, 8, 0);
        assert_param(RubriqueSqlLoo { m20: 0, m28: 2, m24: 2, ..Default::default() }, 9, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 0, m30: 0, ..Default::default() }, 10, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 0, m30: 1, ..Default::default() }, 11, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 0, m30: 2, ..Default::default() }, 12, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 0, m30: 3, ..Default::default() }, 13, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 1, ..Default::default() }, 14, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 2, m34: 0, ..Default::default() }, 15, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 2, m34: 1, ..Default::default() }, 16, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 3, ..Default::default() }, 17, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 4, ..Default::default() }, 18, 0);
        assert_param(RubriqueSqlLoo { m20: 1, m2c: 4, ..Default::default() }, 19, 1);
        assert_param(RubriqueSqlLoo { m20: 2, m38: 0, ..Default::default() }, 20, 0);
        assert_param(RubriqueSqlLoo { m20: 2, m38: 1, ..Default::default() }, 21, 0);
        assert_param(RubriqueSqlLoo { m20: 2, m38: 2, m60: 0, ..Default::default() }, 22, 0);
        assert_param(RubriqueSqlLoo { m20: 2, m38: 2, m60: 1, ..Default::default() }, 23, 0);
        assert_param(RubriqueSqlLoo { m20: 3, ..Default::default() }, 24, 0);
        assert_param(RubriqueSqlLoo { m20: 5, ..Default::default() }, 25, 0);
        assert_param(RubriqueSqlLoo { m20: 7, ..Default::default() }, 26, 0);
        assert_param(RubriqueSqlLoo { m20: 6, ..Default::default() }, 27, 0);
    }

    #[test]
    fn helper_collapse_substitue_puis_efface_les_questions() {
        let mut m = RubriqueSqlLoo::default();
        m.m20 = 0;
        m.m28 = 0;
        m.m24 = 1;
        m.m70 = 12;
        let mut params = params();
        params.valeurs[1] = "x??y?z".into();
        assert_eq!(formater_metadata(&m, &params.valeurs, 0).unwrap(), "x12yz");
    }

    #[test]
    fn helper_strip_les_annotations_sans_supprimer_les_espaces() {
        let mut m = RubriqueSqlLoo::default();
        m.m20 = 0;
        m.m28 = 0;
        m.m24 = 1;
        m.m70 = 50;
        let mut params = params();
        params.valeurs[1] = "varchar(?) \\50".into();
        assert_eq!(formater_metadata(&m, &params.valeurs, 0).unwrap(), "varchar(50) ");
    }

    #[test]
    fn bras_direct_ne_passe_pas_par_le_helper() {
        let mut m = RubriqueSqlLoo::default();
        m.m20 = 0;
        m.m28 = 0;
        m.m24 = 2;
        let mut params = params();
        params.valeurs[7] = "clob\\50 ??".into();
        assert_eq!(
            formater_metadata(&m, &params.valeurs, 0).unwrap(),
            "clob\\50 ??"
        );
    }

    fn p14(a: i32, b: i32) -> String {
        let mut m = RubriqueSqlLoo::default();
        m.m20 = 1;
        m.m2c = 1;
        m.m7c = a;
        m.m80 = b;
        let mut params = params();
        params.valeurs[14] = "decimal(?,?)".into();
        formater_metadata(&m, &params.valeurs, 0).unwrap()
    }

    #[test]
    fn p14_couvre_les_quatre_combinaisons_moins_un() {
        assert_eq!(p14(-1, -1), "decimal(,)");
        assert_eq!(p14(-1, 2), "decimal(2,)");
        assert_eq!(p14(10, -1), "decimal(10,)");
        assert_eq!(p14(10, 2), "decimal(10,2)");
    }

    #[test]
    fn collation_est_limitee_aux_six_bras_prouves() {
        let mut params = params();
        params.valeurs[1] = "varchar(?)".into();
        params.valeurs[4] = "char(?)".into();
        params.valeurs[7] = "clob".into();
        params.valeurs[3] = "varbinary(?)".into();

        let mut p1 = RubriqueSqlLoo::default();
        p1.m24 = 1;
        p1.m70 = 50;
        p1.m48 = "utf8".into();
        assert_eq!(formater_metadata(&p1, &params.valeurs, 0).unwrap(), "varchar(50) COLLATE utf8");

        let mut p4 = RubriqueSqlLoo::default();
        p4.m64 = 2;
        p4.m50 = "fixed".into();
        assert_eq!(formater_metadata(&p4, &params.valeurs, 0).unwrap(), "char(2) COLLATE fixed");

        let mut p7 = RubriqueSqlLoo::default();
        p7.m24 = 2;
        p7.m58 = "long".into();
        assert_eq!(formater_metadata(&p7, &params.valeurs, 0).unwrap(), "clob COLLATE long");

        let mut p3 = RubriqueSqlLoo::default();
        p3.m28 = 2;
        p3.m24 = 1;
        p3.m78 = 4;
        p3.m48 = "no".into();
        p3.m50 = "no".into();
        p3.m58 = "no".into();
        assert_eq!(formater_metadata(&p3, &params.valeurs, 0).unwrap(), "varbinary(4)");
    }

    #[test]
    fn override_hash_choisit_trimme_et_ne_invente_pas_de_fallback() {
        let params = params();
        let mut m = RubriqueSqlLoo::default();
        m.m20 = 4;
        m.m40 = "  left  #  right  ".into();
        assert_eq!(formater_metadata(&m, &params.valeurs, 0).unwrap(), "left");
        assert_eq!(formater_metadata(&m, &params.valeurs, 1).unwrap(), "right");

        m.m40 = "  brut  ".into();
        assert_eq!(formater_metadata(&m, &params.valeurs, 0).unwrap(), "  brut  ");
        m.m40 = "#".into();
        assert_eq!(formater_metadata(&m, &params.valeurs, 0).unwrap(), "");
        assert_eq!(formater_metadata(&m, &params.valeurs, 1).unwrap(), "");
    }

    fn rubrique_valide() -> (Rubrique, ParametresLoo) {
        let mut m = RubriqueSqlLoo::default();
        m.m64 = 50;
        let mut r = Rubrique::nouveau(1, "c", TypeRubrique::TexteAsciiFixe, false);
        r.taille = Some(50);
        r.sql_loo = Some(m);
        r.element_loo = Some(vec![0]);
        let mut params = params();
        params.valeurs[4] = "char(?)".into();
        (r, params)
    }

    #[test]
    fn metadata_absente_ou_obsolete_est_refusee() {
        let (r, params) = rubrique_valide();
        assert_eq!(type_sql_custom(&r, Some(&params)).unwrap(), "char(50)");

        let mut stale = r.clone();
        stale.taille = Some(51);
        assert!(type_sql_custom(&stale, Some(&params)).unwrap_err().contains("obsolètes"));

        let mut sans_metadata = r.clone();
        sans_metadata.sql_loo = None;
        assert!(type_sql_custom(&sans_metadata, Some(&params)).unwrap_err().contains("absentes"));

        let mut sans_brut = r.clone();
        sans_brut.element_loo = None;
        assert!(type_sql_custom(&sans_brut, Some(&params)).unwrap_err().contains("brut absent"));
    }

    #[test]
    fn selecteur_inconnu_et_parametres_tronques_sont_refuses() {
        let params = params();
        let mut m = RubriqueSqlLoo::default();
        m.m20 = 99;
        assert!(formater_metadata(&m, &params.valeurs, 0).unwrap_err().contains("sélecteur"));

        let mut tronques = params.clone();
        tronques.valeurs.pop();
        assert!(formater_metadata(&RubriqueSqlLoo::default(), &tronques.valeurs, 0)
            .unwrap_err()
            .contains("incomplets"));
    }
}
