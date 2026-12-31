//! Préservation du RECT sérialisé des contraintes d'intégrité.
//! Oracle : le fichier original Escartefigue avant sa normalisation par Looping.

use tuxloop::domain::model::{
    Cible, Document, Formalisme, Illustration, Selection,
};
use tuxloop::infra::{loo, loo_write};

fn document() -> Document {
    let octets = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/loo samples/Escartefigue_MCD1_DB2_ZOS.loo"
    ))
    .expect("lecture Escartefigue");
    let parsed = loo::parse(&octets).expect("parse Escartefigue");
    assert!(parsed.avertissements.is_empty(), "{:?}", parsed.avertissements);
    parsed.document
}

fn contrainte<'a>(doc: &'a Document, nom: &str) -> &'a Illustration {
    doc.illustrations.iter()
        .find(|ill| matches!(ill, Illustration::Contrainte { nom: n, .. } if n == nom))
        .unwrap_or_else(|| panic!("contrainte {nom} absente"))
}

fn contrainte_par_id(doc: &Document, id: u32) -> &Illustration {
    doc.illustrations.iter()
        .find(|ill| matches!(ill, Illustration::Contrainte { id: autre, .. } if *autre == id))
        .unwrap_or_else(|| panic!("contrainte {id} absente"))
}

fn contrainte_mut_par_id(doc: &mut Document, id: u32) -> &mut Illustration {
    doc.illustrations.iter_mut()
        .find(|ill| matches!(ill, Illustration::Contrainte { id: autre, .. } if *autre == id))
        .unwrap_or_else(|| panic!("contrainte {id} absente"))
}

fn identifiant(ill: &Illustration) -> u32 {
    match ill {
        Illustration::Contrainte { id, .. } => *id,
        _ => panic!("illustration qui n'est pas une contrainte"),
    }
}

fn rectangle(ill: &Illustration) -> [i32; 4] {
    match ill {
        Illustration::Contrainte { rect_loo: Some(rect), .. } => rect.rect,
        _ => panic!("RECT brut de contrainte absent"),
    }
}

fn centre(ill: &Illustration) -> (i32, i32) {
    match ill {
        Illustration::Contrainte { x, y, .. } => (*x as i32, *y as i32),
        _ => panic!("illustration qui n'est pas une contrainte"),
    }
}

fn assert_avertissement_rect(avertissements: &[String]) {
    let warnings: Vec<&String> = avertissements.iter()
        .filter(|w| w.contains("rectangle original non rejoué"))
        .collect();
    assert_eq!(warnings.len(), 1, "{avertissements:?}");
}

fn assert_seconde_passe_sans_rect_stale(octets: &[u8], doc: &Document) {
    let (second, warnings) = loo_write::serialize(doc);
    assert!(!warnings.iter().any(|w| w.contains("rectangle original non rejoué")), "{warnings:?}");
    assert_eq!(octets, second, "second aller-retour non idempotent");
}

#[test]
fn escartefigue_preserve_les_rect_before_save_et_la_seconde_passe() {
    let doc = document();
    let attendus = [
        ("Contrainte 1", [1942, 642, 2018, 678]),
        ("Contrainte 2", [902, 542, 978, 578]),
        ("Contrainte 4", [787, 352, 873, 388]),
    ];
    for (nom, attendu) in attendus {
        assert_eq!(rectangle(contrainte(&doc, nom)), attendu, "RECT initial de {nom}");
    }

    let (octets, warnings) = loo_write::serialize(&doc);
    assert!(warnings.is_empty(), "{warnings:?}");
    let relu = loo::parse(&octets).expect("re-parse RECT Escartefigue");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    for (nom, attendu) in attendus {
        assert_eq!(rectangle(contrainte(&relu.document, nom)), attendu, "RECT relu de {nom}");
    }
    assert_seconde_passe_sans_rect_stale(&octets, &relu.document);
}

fn verifier_deplacement(dx: f32, dy: f32, centre_attendu: (i32, i32), rect_attendu: [i32; 4]) {
    let mut doc = document();
    let id = identifiant(contrainte(&doc, "Contrainte 1"));
    assert!(doc.deplacer_cible(Cible::Illustration(id), dx, dy, Formalisme::Mcd));
    let (octets, warnings) = loo_write::serialize(&doc);
    assert!(warnings.is_empty(), "{warnings:?}");
    let relu = loo::parse(&octets).expect("re-parse contrainte déplacée");
    let deplacee = contrainte_par_id(&relu.document, id);
    assert_eq!(centre(deplacee), centre_attendu);
    assert_eq!(rectangle(deplacee), rect_attendu);
    assert_seconde_passe_sans_rect_stale(&octets, &relu.document);
}

#[test]
fn deplacement_translate_le_rect_avec_le_delta_des_centres_serialises() {
    verifier_deplacement(10.0, 20.0, (1990, 680), [1952, 662, 2028, 698]);
    // 1980 + 1,75 et 660 + 2,75 sont tronqués à 1981 et 662 dans le fichier :
    // le RECT doit utiliser ce delta (1, 2), pas le delta f32 (1,75, 2,75).
    verifier_deplacement(1.75, 2.75, (1981, 662), [1943, 644, 2019, 680]);
}

#[derive(Clone, Copy)]
enum Edition {
    Nom,
    Commentaire,
    Sql,
    Type,
    Rayon,
    Version,
}

fn verifier_edition_stale(edition: Edition) {
    let mut doc = document();
    let id = identifiant(contrainte(&doc, "Contrainte 1"));
    match contrainte_mut_par_id(&mut doc, id) {
        Illustration::Contrainte {
            nom, commentaire, script_sql, type_contrainte, rayon, rect_loo, ..
        } => match edition {
            Edition::Nom => *nom = "Contrainte renommée".into(),
            Edition::Commentaire => *commentaire = "Commentaire modifié".into(),
            Edition::Sql => *script_sql = "alter table NOUVELLE\n;".into(),
            Edition::Type => *type_contrainte = 2,
            Edition::Rayon => *rayon += 1,
            Edition::Version => {
                rect_loo.as_mut().expect("RECT original").version = 50;
            }
        },
        _ => unreachable!(),
    }

    let (octets, warnings) = loo_write::serialize(&doc);
    assert_avertissement_rect(&warnings);
    let relu = loo::parse(&octets).expect("re-parse édition avec RECT stale");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_eq!(rectangle(contrainte_par_id(&relu.document, id)), [0; 4]);
    assert_eq!(
        rectangle(contrainte(&relu.document, "Contrainte 2")),
        [902, 542, 978, 578],
        "une édition ne doit pas invalider les autres contraintes",
    );
    assert_seconde_passe_sans_rect_stale(&octets, &relu.document);
}

#[test]
fn editions_non_prouvees_rejettent_seulement_le_rect_stale() {
    for edition in [
        Edition::Nom,
        Edition::Commentaire,
        Edition::Sql,
        Edition::Type,
        Edition::Rayon,
        Edition::Version,
    ] {
        verifier_edition_stale(edition);
    }
}

#[test]
fn collage_efface_le_rect_et_les_arcs_sans_modifier_la_source() {
    let doc = document();
    let source = contrainte(&doc, "Contrainte 1");
    let id = identifiant(source);
    let rect_source = rectangle(source);
    let mut selection = Selection::default();
    selection.illustrations.insert(id);
    let extrait = doc.extraire(&selection);

    let mut cible = Document::neuf();
    let collee = cible.coller(&extrait, 10.0, 20.0).expect("collage contrainte");
    let ill = cible.illustrations.iter()
        .find(|i| collee.illustrations.contains(&i.id()))
        .expect("contrainte collée");
    match ill {
        Illustration::Contrainte { arcs_loo, rect_loo, .. } => {
            assert!(arcs_loo.is_none());
            assert!(rect_loo.is_none());
        }
        _ => panic!("variante inattendue"),
    }
    assert_eq!(rectangle(contrainte(&doc, "Contrainte 1")), rect_source);
}

#[test]
fn ancien_json_sans_rect_reste_valide_et_silencieux() {
    let doc = document();
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    for ill in valeur.as_object_mut().unwrap()
        .get_mut("illustrations").unwrap().as_array_mut().unwrap()
    {
        if let Some(objet) = ill.get_mut("Contrainte").and_then(|v| v.as_object_mut()) {
            objet.remove("rect_loo");
        }
    }
    let ancien: Document = serde_json::from_value(valeur).expect("ancien JSON document");
    for ill in &ancien.illustrations {
        if let Illustration::Contrainte { rect_loo, .. } = ill {
            assert!(rect_loo.is_none());
        }
    }
    let (_, warnings) = loo_write::serialize(&ancien);
    assert!(!warnings.iter().any(|w| w.contains("rectangle original non rejoué")), "{warnings:?}");
}
