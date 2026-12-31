//! Préservation des textes et scripts SQL des contraintes d'intégrité.
//! Oracle : save Proton original Escartefigue, qui ne change aucun de ces textes.

use tuxloop::domain::model::{Document, Illustration, TextesContrainteLoo};
use tuxloop::infra::{loo, loo_write};

fn escartefigue() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/loo samples/Escartefigue_MCD1_DB2_ZOS.loo"
    ))
    .expect("lecture Escartefigue")
}

fn document() -> Document {
    let parsed = loo::parse(&escartefigue()).expect("parse Escartefigue");
    assert!(parsed.avertissements.is_empty(), "{:?}", parsed.avertissements);
    parsed.document
}

fn contrainte<'a>(doc: &'a Document, nom: &str) -> &'a Illustration {
    doc.illustrations.iter()
        .find(|ill| matches!(ill, Illustration::Contrainte { nom: n, .. } if n == nom))
        .unwrap_or_else(|| panic!("contrainte {nom} absente"))
}

fn contrainte_mut<'a>(doc: &'a mut Document, nom: &str) -> &'a mut Illustration {
    doc.illustrations.iter_mut()
        .find(|ill| matches!(ill, Illustration::Contrainte { nom: n, .. } if n == nom))
        .unwrap_or_else(|| panic!("contrainte {nom} absente"))
}

fn textes(ill: &Illustration) -> &TextesContrainteLoo {
    match ill {
        Illustration::Contrainte { textes_loo: Some(t), .. } => t,
        _ => panic!("métadonnées de contrainte absentes"),
    }
}

fn script(ill: &Illustration) -> &str {
    match ill {
        Illustration::Contrainte { script_sql, .. } => script_sql,
        _ => panic!("illustration qui n'est pas une contrainte"),
    }
}

fn type_contrainte(ill: &Illustration) -> i32 {
    match ill {
        Illustration::Contrainte { type_contrainte, .. } => *type_contrainte,
        _ => panic!("illustration qui n'est pas une contrainte"),
    }
}

#[test]
fn escartefigue_preserve_tous_les_textes_des_contraintes() {
    let doc = document();
    let sql1 = "alter table TRPEADRS\nforeign key (VILLIDEN, CPOSIDEN)\nreferences TYGEVICP(VILLIDEN, CPOSIDEN)\n;";
    let sql2 = "alter table TCCOCLOS\nforeign key(PERSIDEN, CPTEIDEN)\nreferences TCCOOUVR(PERSIDEN, CPTEIDEN)\n;";
    let sql4 = "alter table TCCOPROC\nadd constraint\ncheck MDANIDEN<>MDTRIDEN\n;";
    assert_eq!(script(contrainte(&doc, "Contrainte 1")), sql1);
    assert_eq!(script(contrainte(&doc, "Contrainte 2")), sql2);
    assert_eq!(script(contrainte(&doc, "Contrainte 4")), sql4);
    assert_eq!(type_contrainte(contrainte(&doc, "Contrainte 1")), 4);
    assert_eq!(type_contrainte(contrainte(&doc, "Contrainte 2")), 4);
    assert_eq!(type_contrainte(contrainte(&doc, "Contrainte 4")), 0);
    assert!(textes(contrainte(&doc, "Contrainte 1")).textes_objet.slot2_csl1.is_empty());
    assert_eq!(textes(contrainte(&doc, "Contrainte 1")).slot1_elements.len(), 240);

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse textes contraintes");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    for nom in ["Contrainte 1", "Contrainte 2", "Contrainte 4"] {
        let avant = contrainte(&doc, nom);
        let apres = contrainte(&relu.document, nom);
        assert_eq!(script(apres), script(avant));
        assert_eq!(type_contrainte(apres), type_contrainte(avant));
        assert_eq!(textes(apres), textes(avant), "textes bruts de {nom}");
    }

    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, second, "second aller-retour non idempotent");
}

#[test]
fn edition_et_effacement_sql_regenerent_seulement_csl2() {
    let mut doc = document();
    let elements_originaux = textes(contrainte(&doc, "Contrainte 1")).slot1_elements.clone();
    match contrainte_mut(&mut doc, "Contrainte 1") {
        Illustration::Contrainte { script_sql, .. } => {
            *script_sql = "alter table NOUVELLE\nadd constraint CF\ncheck (A <> B)\n;".into();
        }
        _ => unreachable!(),
    }

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert_eq!(avertissements.len(), 1, "{avertissements:?}");
    assert!(avertissements[0].contains("rectangle original non rejoué"), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse script modifié");
    let modifiee = contrainte(&relu.document, "Contrainte 1");
    assert_eq!(script(modifiee), "alter table NOUVELLE\nadd constraint CF\ncheck (A <> B)\n;");
    assert_eq!(textes(modifiee).slot1_csl2, [
        "alter table NOUVELLE", "add constraint CF", "check (A <> B)", ";",
    ]);
    assert_eq!(textes(modifiee).slot1_elements, elements_originaux);

    let mut efface = relu.document;
    match contrainte_mut(&mut efface, "Contrainte 1") {
        Illustration::Contrainte { script_sql, .. } => script_sql.clear(),
        _ => unreachable!(),
    }
    let (octets, avertissements) = loo_write::serialize(&efface);
    assert_eq!(avertissements.len(), 1, "{avertissements:?}");
    assert!(avertissements[0].contains("rectangle original non rejoué"), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse script effacé");
    let effacee = contrainte(&relu.document, "Contrainte 1");
    assert_eq!(script(effacee), "");
    assert!(textes(effacee).slot1_csl2.is_empty());
    assert_eq!(textes(effacee).slot1_elements, elements_originaux);
}

#[test]
fn changement_de_type_invalide_seulement_l_element_brut() {
    let mut doc = document();
    let avant = contrainte(&doc, "Contrainte 1");
    let sql_original = script(avant).to_string();
    let elements_originaux = textes(avant).slot1_elements.clone();
    match contrainte_mut(&mut doc, "Contrainte 1") {
        Illustration::Contrainte { type_contrainte, .. } => *type_contrainte = 2,
        _ => unreachable!(),
    }

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.iter().any(|w| w.contains("type modifié")));
    let relu = loo::parse(&octets).expect("re-parse type modifié");
    let modifiee = contrainte(&relu.document, "Contrainte 1");
    assert_eq!(type_contrainte(modifiee), 2);
    assert_eq!(script(modifiee), sql_original);
    assert_eq!(textes(modifiee).slot1_csl2, textes(contrainte(&doc, "Contrainte 1")).slot1_csl2);
    let elements = &textes(modifiee).slot1_elements;
    assert_ne!(elements, &elements_originaux);
    assert_eq!(elements.len(), 240);
    assert_eq!(i32::from_le_bytes(elements[220..224].try_into().unwrap()), 2);
}

#[test]
fn renommage_et_commentaire_regenerent_leurs_lignes_sans_perdre_sql() {
    let mut doc = document();
    let sql_original = script(contrainte(&doc, "Contrainte 2")).to_string();
    let elements_originaux = textes(contrainte(&doc, "Contrainte 2")).slot1_elements.clone();
    match contrainte_mut(&mut doc, "Contrainte 2") {
        Illustration::Contrainte { nom, commentaire, .. } => {
            *nom = "Contrainte renommée".into();
            *commentaire = "ligne 1\nligne 2".into();
        }
        _ => unreachable!(),
    }

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert_eq!(avertissements.len(), 1, "{avertissements:?}");
    assert!(avertissements[0].contains("rectangle original non rejoué"), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse nom et commentaire");
    let modifiee = contrainte(&relu.document, "Contrainte renommée");
    assert_eq!(script(modifiee), sql_original);
    assert_eq!(textes(modifiee).textes_objet.slot0_csl1, ["Contrainte renommée"]);
    assert_eq!(textes(modifiee).textes_objet.slot0_texte, "");
    assert_eq!(textes(modifiee).textes_objet.slot2_csl1, ["ligne 1", "ligne 2"]);
    assert_eq!(textes(modifiee).slot1_elements, elements_originaux);

    let mut efface = relu.document;
    match contrainte_mut(&mut efface, "Contrainte renommée") {
        Illustration::Contrainte { commentaire, .. } => commentaire.clear(),
        _ => unreachable!(),
    }
    let (octets, _) = loo_write::serialize(&efface);
    let relu = loo::parse(&octets).expect("re-parse commentaire effacé");
    assert_eq!(
        textes(contrainte(&relu.document, "Contrainte renommée")).textes_objet.slot2_csl1,
        [String::new()]
    );
}

#[test]
fn ancien_json_sans_script_ni_textes_bruts_reste_valide() {
    let doc = document();
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    for ill in valeur.as_object_mut().unwrap()
        .get_mut("illustrations").unwrap().as_array_mut().unwrap()
    {
        if let Some(objet) = ill.get_mut("Contrainte").and_then(|v| v.as_object_mut()) {
            objet.remove("script_sql");
            objet.remove("textes_loo");
        }
    }
    let ancien: Document = serde_json::from_value(valeur).expect("ancien JSON document");
    for ill in &ancien.illustrations {
        if let Illustration::Contrainte { script_sql, textes_loo, .. } = ill {
            assert!(script_sql.is_empty());
            assert!(textes_loo.is_none());
        }
    }
}
