//! Oracle direct : MCD_CTF original et save original sans édition préservent
//! les deux structures OLE du texte central ; le port les remplaçait par son gabarit.

use tuxloop::domain::model::{Document, Heritage, Selection};
use tuxloop::infra::{loo, loo_write};

const DATES_ORIGINAL: [u8; 24] = [
    0, 0, 0, 0, 0x3F, 0xD3, 0x11, 0xFB, 0x1A, 0xA4, 0xE6, 0x40,
    0, 0, 0, 0, 0x3F, 0xD3, 0x11, 0xFB, 0x1A, 0xA4, 0xE6, 0x40,
];
const DATES_GABARIT: [u8; 24] = [
    0, 0, 0, 0, 0xE7, 0xD5, 0xC4, 0x73, 0x5C, 0xA2, 0xE6, 0x40,
    0, 0, 0, 0, 0xE7, 0xD5, 0xC4, 0x73, 0x5C, 0xA2, 0xE6, 0x40,
];

fn document() -> Document {
    let octets = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/loo samples/MCD_CTF_original.loo"
    ))
    .expect("lecture MCD_CTF original");
    let parsed = loo::parse(&octets).expect("parse MCD_CTF original");
    assert!(parsed.avertissements.is_empty(), "{:?}", parsed.avertissements);
    assert_eq!(parsed.document.heritages.len(), 1);
    parsed.document
}

fn dates(h: &Heritage) -> [u8; 24] {
    h.slot1_loo.as_ref().expect("métadonnées slot 1 absentes").dates
}

#[test]
fn no_edit_preserve_les_24_octets_et_la_seconde_passe() {
    let doc = document();
    assert_eq!(dates(&doc.heritages[0]), DATES_ORIGINAL);

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse MCD_CTF");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_eq!(dates(&relu.document.heritages[0]), DATES_ORIGINAL);

    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, second, "second aller-retour non idempotent");
}

#[test]
fn semantique_modifiee_reproduit_exactement_le_repli_generique() {
    let mut doc = document();
    doc.heritages[0].position += 1;
    let position = doc.heritages[0].position;

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.iter().any(|w| w.contains("dates du texte slot 1")),
        "{avertissements:?}");
    let mut sans_metadata = doc.clone();
    sans_metadata.heritages[0].slot1_loo = None;
    let (attendu, avertissements) = loo_write::serialize(&sans_metadata);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, attendu, "le repli avec metadata obsolète diffère du writer générique");

    let relu = loo::parse(&octets).expect("re-parse position modifiée");
    assert_eq!(relu.document.heritages[0].position, position);
    assert_eq!(dates(&relu.document.heritages[0]), DATES_GABARIT);
}

#[test]
fn edition_puis_restauration_ne_ressuscite_pas_les_dates() {
    let mut doc = document();
    let position = doc.heritages[0].position;
    doc.heritages[0].position += 1;
    doc.heritages[0].invalider_semantique_loo();
    doc.heritages[0].position = position;
    assert!(doc.heritages[0].slot1_loo.is_none());

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse édition restaurée");
    assert_eq!(relu.document.heritages[0].position, position);
    assert_eq!(dates(&relu.document.heritages[0]), DATES_GABARIT);
}

#[test]
fn collage_efface_les_dates_sans_modifier_la_source() {
    let source = document();
    let mut selection = Selection::default();
    selection.heritages.insert(source.heritages[0].id);
    let extrait = source.extraire(&selection);
    let mut cible = Document::neuf();
    cible.coller(&extrait, 10.0, 20.0).expect("collage héritage MCD_CTF");

    assert_eq!(cible.heritages.len(), 1);
    assert!(cible.heritages[0].slot1_loo.is_none());
    assert_eq!(dates(&source.heritages[0]), DATES_ORIGINAL);
}

#[test]
fn ancien_json_sans_slot1_reste_valide() {
    let doc = document();
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    valeur["heritages"][0].as_object_mut().unwrap().remove("slot1_loo");
    let ancien: Document = serde_json::from_value(valeur).expect("ancien JSON document");
    assert!(ancien.heritages[0].slot1_loo.is_none());
}
