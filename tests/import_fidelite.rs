//! Fidélité de l'import : le parseur ne doit pas inventer de clés, de rubriques
//! ou de noms absents du fichier original. Régression 2026-12-27.

use tuxloop::infra::{loo, loo_write};

fn cassure() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/loo samples/cassure_example.loo"
    ))
    .expect("lecture cassure_example.loo")
}

#[test]
fn entite_sans_rubrique_reste_sans_rubrique() {
    let doc = loo::parse(&cassure()).expect("parse cassure").document;
    let tuser = doc
        .entites
        .iter()
        .find(|e| e.nom == "tuser")
        .expect("entité tuser");
    assert!(
        tuser.rubriques.is_empty(),
        "l'original n'a aucune rubrique pour tuser, le port en a inventé : {:?}",
        tuser.rubriques
    );
}

#[test]
fn rubrique_non_cle_reste_non_cle_apres_round_trip() {
    let doc1 = loo::parse(&cassure()).expect("parse cassure").document;
    let (octets, _) = loo_write::serialize(&doc1);
    let doc2 = loo::parse(&octets).expect("re-parse cassure").document;

    for (etape, doc) in [("import", &doc1), ("round-trip", &doc2)] {
        let entite = doc
            .entites
            .iter()
            .find(|e| e.nom == "stocker")
            .expect("entité stocker");
        assert!(
            !entite.rubriques[0].identifiant,
            "{etape} : la première rubrique de l'entité stocker était non clé dans l'original"
        );
        let association = doc
            .associations
            .iter()
            .find(|a| a.nom == "stocker")
            .expect("association stocker");
        assert!(
            !association.rubriques[0].identifiant,
            "{etape} : la première rubrique de l'association stocker était non clé dans l'original"
        );
    }
}

#[test]
fn blob_original_conserve_par_json_et_ancien_json_reste_valide() {
    let doc = loo::parse(&cassure()).expect("parse cassure").document;
    let blob = doc.blob_orig.clone().expect("blob original");
    assert_eq!(blob.len(), 2188);
    let zooms = doc.zooms_orig.expect("zooms originaux");
    assert_eq!(zooms, [103, 103, 100, 100]);

    let json = serde_json::to_string(&doc).expect("sérialisation JSON");
    let relu: tuxloop::domain::model::Document =
        serde_json::from_str(&json).expect("re-lecture JSON");
    assert_eq!(relu.blob_orig.as_deref(), Some(blob.as_slice()));
    assert_eq!(relu.zooms_orig, Some(zooms));

    let ancien = serde_json::to_string(&tuxloop::domain::model::Document::neuf())
        .expect("sérialisation d'un document sans blob");
    assert!(!ancien.contains("blob_orig"));
    assert!(!ancien.contains("zooms_orig"));
    let relu: tuxloop::domain::model::Document =
        serde_json::from_str(&ancien).expect("re-lecture de l'ancien JSON");
    assert!(relu.blob_orig.is_none());
    assert!(relu.zooms_orig.is_none());
}

fn zooms_dans(octets: &[u8]) -> [i32; 4] {
    assert!(octets.len() >= 0x8b4);
    let mut zooms = [0; 4];
    for (i, zoom) in zooms.iter_mut().enumerate() {
        let off = 0x8a4 + i * 4;
        *zoom = i32::from_le_bytes(octets[off..off + 4].try_into().unwrap());
    }
    zooms
}

#[test]
fn zooms_originaux_conserves_par_ecriture() {
    for (nom, attendu) in [
        ("MCD_CTF_original.loo", [50, 50, 100, 100]),
        ("Exercice-entreprise.loo", [100, 100, 100, 100]),
        ("dialogue_probe.loo", [119, 119, 100, 100]),
    ] {
        let path = format!("{}/tests/fixtures/loo samples/{nom}", env!("CARGO_MANIFEST_DIR"));
        let octets = std::fs::read(&path).unwrap_or_else(|e| panic!("lecture {path} : {e}"));
        let doc = loo::parse(&octets).unwrap_or_else(|e| panic!("parse {nom} : {e}")).document;
        assert_eq!(doc.zooms_orig, Some(attendu), "{nom}");

        let (ecrit, _) = loo_write::serialize(&doc);
        assert_eq!(zooms_dans(&ecrit), attendu, "{nom}");
        let relu = loo::parse(&ecrit).unwrap_or_else(|e| panic!("re-parse {nom} : {e}")).document;
        assert_eq!(relu.zooms_orig, Some(attendu), "{nom}");
    }

    let nouveau = tuxloop::domain::model::Document::neuf();
    let (ecrit, _) = loo_write::serialize(&nouveau);
    assert_eq!(zooms_dans(&ecrit), [200, 200, 100, 100]);
}

fn i32_blob_dans(octets: &[u8], off: usize) -> i32 {
    let pos = 0x18 + off;
    i32::from_le_bytes(octets[pos..pos + 4].try_into().unwrap())
}

#[test]
fn hauteur_uml_v32_est_normalisee_puis_ecrite() {
    let path = format!(
        "{}/tests/fixtures/loo samples/Fichier_source_MCD_Looping.loo",
        env!("CARGO_MANIFEST_DIR")
    );
    let octets = std::fs::read(&path).unwrap_or_else(|e| panic!("lecture {path} : {e}"));
    assert_eq!(i32_blob_dans(&octets, 0), 32);
    assert_eq!(i32_blob_dans(&octets, 0x1CC), 60);
    assert_eq!(i32_blob_dans(&octets, 0x6A8), 0);

    let doc = loo::parse(&octets).expect("parse v32").document;
    assert_eq!(doc.hauteur_entete_uml, 30);
    let (ecrit, _) = loo_write::serialize(&doc);
    assert_eq!(i32_blob_dans(&ecrit, 0), 51);
    assert_eq!(i32_blob_dans(&ecrit, 0x6A8), 30);
    let relu = loo::parse(&ecrit).expect("re-parse v32 normalisé").document;
    assert_eq!(relu.hauteur_entete_uml, 30);
}

#[test]
fn hauteur_uml_applique_le_plancher_m538_sur_deux() {
    let mut octets = cassure();
    octets[0x18 + 0x6A8..0x18 + 0x6AC].copy_from_slice(&0i32.to_le_bytes());
    octets[0x18 + 0x1CC..0x18 + 0x1D0].copy_from_slice(&80i32.to_le_bytes());

    let doc = loo::parse(&octets).expect("parse plancher m_a14").document;
    assert_eq!(doc.arrondi_asso, [60, 80]);
    assert_eq!(doc.hauteur_entete_uml, 40);
    let (ecrit, _) = loo_write::serialize(&doc);
    assert_eq!(i32_blob_dans(&ecrit, 0x1CC), 80);
    assert_eq!(i32_blob_dans(&ecrit, 0x6A8), 40);
    let relu = loo::parse(&ecrit).expect("re-parse plancher m_a14").document;
    assert_eq!(relu.hauteur_entete_uml, 40);
}

#[test]
fn ancien_json_sans_hauteur_uml_utilise_le_defaut() {
    let mut valeur = serde_json::to_value(tuxloop::domain::model::Document::neuf())
        .expect("document JSON");
    valeur.as_object_mut().unwrap().remove("hauteur_entete_uml");
    let relu: tuxloop::domain::model::Document =
        serde_json::from_value(valeur).expect("ancien JSON sans hauteur UML");
    assert_eq!(relu.hauteur_entete_uml, 30);
}

#[test]
fn script_embarque_est_ecrit_sans_regeneration() {
    for nom in ["MCD_CTF_original.loo", "Exercice-entreprise.loo"] {
        let path = format!("{}/tests/fixtures/loo samples/{nom}", env!("CARGO_MANIFEST_DIR"));
        let octets = std::fs::read(&path).unwrap_or_else(|e| panic!("lecture {path} : {e}"));
        let doc = loo::parse(&octets).unwrap_or_else(|e| panic!("parse {nom} : {e}")).document;
        assert!(doc.script.is_empty(), "{nom} : script original non vide");

        let (ecrit, _) = loo_write::serialize(&doc);
        let relu = loo::parse(&ecrit).unwrap_or_else(|e| panic!("re-parse {nom} : {e}")).document;
        assert!(relu.script.is_empty(), "{nom} : le port a régénéré un script vide");
    }

    let nouveau = tuxloop::domain::model::Document::neuf();
    let (ecrit, _) = loo_write::serialize(&nouveau);
    let relu = loo::parse(&ecrit).expect("re-parse document neuf").document;
    assert!(relu.script.is_empty(), "un document neuf ne doit pas recevoir de script au save");

    let mut personnalise = tuxloop::domain::model::Document::neuf();
    personnalise.script = "-- script conservé\r\n".into();
    let (ecrit, _) = loo_write::serialize(&personnalise);
    let relu = loo::parse(&ecrit).expect("re-parse script personnalisé").document;
    assert_eq!(relu.script, personnalise.script);
}
