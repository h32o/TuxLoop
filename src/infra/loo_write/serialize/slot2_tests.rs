use crate::domain::model::*;
use crate::infra::loo;

fn fixture() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/loo samples/dialogue_probe.loo"
    ))
    .expect("lecture dialogue_probe.loo")
}

fn forme(slot: &Option<Vec<String>>, attendue: &[&str]) -> bool {
    slot.as_ref().map(|v| {
        v.len() == attendue.len()
            && v.iter().zip(attendue.iter()).all(|(a, b)| a.as_str() == *b)
    }).unwrap_or(false)
}

#[derive(Debug, PartialEq)]
struct Formes {
    associations_absentes: usize,
    associations_vides: usize,
    entites_absentes: usize,
    entites_vides: usize,
    heritage_absent: usize,
    heritage_vide: usize,
}

fn formes(doc: &Document) -> Formes {
    Formes {
        associations_absentes: doc.associations.iter()
            .filter(|a| forme(&a.slot2_csl1_loo, &[])).count(),
        associations_vides: doc.associations.iter()
            .filter(|a| forme(&a.slot2_csl1_loo, &[""])).count(),
        entites_absentes: doc.entites.iter()
            .filter(|e| e.uml_loo.is_none() && forme(&e.slot2_csl1_loo, &[])).count(),
        entites_vides: doc.entites.iter()
            .filter(|e| e.uml_loo.is_none() && forme(&e.slot2_csl1_loo, &[""])).count(),
        heritage_absent: doc.heritages.iter()
            .filter(|h| forme(&h.slot2_csl1_loo, &[])).count(),
        heritage_vide: doc.heritages.iter()
            .filter(|h| forme(&h.slot2_csl1_loo, &[""])).count(),
    }
}

fn formes_dialogue() -> Formes {
    Formes {
        associations_absentes: 16,
        associations_vides: 1,
        entites_absentes: 13,
        entites_vides: 2,
        heritage_absent: 1,
        heritage_vide: 0,
    }
}

#[test]
fn dialogue_preserve_les_formes_slot2_et_la_taille_originale() {
    let parsed = loo::parse(&fixture()).expect("parse dialogue");
    assert!(parsed.avertissements.is_empty(), "{:?}", parsed.avertissements);
    let doc = parsed.document;
    assert_eq!(formes(&doc), formes_dialogue());

    let (octets, avertissements) = crate::infra::loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    // Save Proton original : 247585 octets ; l'ancien port en produisait 247577.
    assert_eq!(octets.len(), 247585);
    let relu = loo::parse(&octets).expect("re-parse dialogue");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_eq!(formes(&relu.document), formes_dialogue());

    let (second, avertissements) = crate::infra::loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, second, "second aller-retour non idempotent");
}

#[test]
fn edition_du_commentaire_ne_rejoue_pas_la_forme_vide() {
    let mut doc = loo::parse(&fixture()).expect("parse commentaire").document;
    assert!(forme(&doc.heritages[0].slot2_csl1_loo, &[]));
    doc.heritages[0].commentaire = "Note\nSuite".into();
    doc.heritages[0].invalider_semantique_loo();

    let (octets, avertissements) = crate::infra::loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse commentaire");
    assert_eq!(relu.document.heritages[0].commentaire, "Note\nSuite");
    assert_eq!(relu.document.heritages[0].slot2_csl1_loo, None);
}

#[test]
fn ancien_json_sans_slot2_reste_valide() {
    let mut doc = Document::neuf();
    let entite_id = doc.ajouter_entite(0.0, 0.0);
    doc.ajouter_association(200.0, 0.0);
    let heritage_id = doc.heritage_parent(entite_id);
    assert!(doc.heritages.iter().any(|h| h.id == heritage_id));

    let json_e = serde_json::to_string(&doc.entites[0]).expect("JSON entité");
    let json_a = serde_json::to_string(&doc.associations[0]).expect("JSON association");
    let json_h = serde_json::to_string(&doc.heritages[0]).expect("JSON héritage");
    for json in [&json_e, &json_a, &json_h] {
        assert!(!json.contains("slot2_csl1_loo"));
    }
    let e: Entite = serde_json::from_str(&json_e).expect("ancien JSON entité");
    let a: Association = serde_json::from_str(&json_a).expect("ancien JSON association");
    let h: Heritage = serde_json::from_str(&json_h).expect("ancien JSON héritage");
    assert!(e.slot2_csl1_loo.is_none());
    assert!(a.slot2_csl1_loo.is_none());
    assert!(h.slot2_csl1_loo.is_none());
}

#[test]
fn collage_conserve_la_forme_slot2() {
    let original = loo::parse(&fixture()).expect("parse collage slot2").document;
    let mut selection = Selection::default();
    selection.tout_selectionner(&original);
    let extrait = original.extraire(&selection);
    let mut cible = Document::neuf();
    cible.coller(&extrait, 0.0, 0.0).expect("collage slot2");
    assert_eq!(formes(&cible), formes_dialogue());
}
