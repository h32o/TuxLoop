//! Préservation des noms courts et commentaires des entités/associations.
//! Oracle : save Proton original Escartefigue, qui ne change aucun de ces textes.

use tuxloop::domain::model::Document;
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

#[test]
fn escartefigue_preserve_tous_les_textes_d_entites_et_associations() {
    let doc = document();
    assert_eq!(doc.entites.len(), 15);
    assert_eq!(doc.associations.len(), 17);
    assert_eq!(doc.entites.iter().filter(|e| !e.commentaire.is_empty()).count(), 12);
    assert_eq!(doc.associations.iter().filter(|a| !a.commentaire.is_empty()).count(), 2);
    assert_eq!(doc.entites[0].commentaire, "personne");
    assert_eq!(doc.entites[0].textes_loo.as_ref().unwrap().slot0_texte, "TRPEPERS");
    let relation = doc.associations.iter()
        .find(|a| a.nom == "TYGEVICP_ville_cp")
        .expect("relation ville CP");
    assert_eq!(relation.commentaire, "correspondance ville CP");
    assert_eq!(relation.textes_loo.as_ref().unwrap().slot0_texte, "TYGEVICP");

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse textes Escartefigue");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    for (avant, apres) in doc.entites.iter().zip(&relu.document.entites) {
        assert_eq!(apres.nom, avant.nom);
        assert_eq!(apres.commentaire, avant.commentaire);
        assert_eq!(apres.textes_loo, avant.textes_loo);
    }
    for (avant, apres) in doc.associations.iter().zip(&relu.document.associations) {
        assert_eq!(apres.nom, avant.nom);
        assert_eq!(apres.commentaire, avant.commentaire);
        assert_eq!(apres.textes_loo, avant.textes_loo);
    }

    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, second, "second aller-retour non idempotent");
}

#[test]
fn renommage_ne_rejoue_pas_l_ancien_nom_court() {
    let mut doc = document();
    doc.entites[0].nom = "NOUVEAU_nom".into();
    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.iter().any(|w| w.contains("TRPEPERS") && w.contains("nom modifié")));

    let relu = loo::parse(&octets).expect("re-parse renommage");
    let entite = &relu.document.entites[0];
    assert_eq!(entite.nom, "NOUVEAU_nom");
    assert_eq!(entite.commentaire, "personne");
    let textes = entite.textes_loo.as_ref().unwrap();
    assert_eq!(textes.slot0_csl1, ["NOUVEAU_nom"]);
    assert_eq!(textes.slot0_texte, "");
    assert_eq!(relu.document.entites[1].textes_loo.as_ref().unwrap().slot0_texte, "TRPEPEPM");
}

#[test]
fn edition_et_effacement_du_commentaire_regenerent_les_lignes() {
    let mut doc = document();
    doc.entites[0].commentaire = "ligne 1\nligne 2".into();
    let relation = doc.associations.iter_mut()
        .find(|a| a.nom == "TYGEVICP_ville_cp")
        .unwrap();
    relation.commentaire = "association 1\nassociation 2".into();

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse commentaires");
    let entite = &relu.document.entites[0];
    assert_eq!(entite.commentaire, "ligne 1\nligne 2");
    assert_eq!(entite.textes_loo.as_ref().unwrap().slot2_csl1, ["ligne 1", "ligne 2"]);
    assert_eq!(entite.textes_loo.as_ref().unwrap().slot0_texte, "TRPEPERS");
    let relation = relu.document.associations.iter()
        .find(|a| a.nom == "TYGEVICP_ville_cp")
        .unwrap();
    assert_eq!(relation.commentaire, "association 1\nassociation 2");
    assert_eq!(
        relation.textes_loo.as_ref().unwrap().slot2_csl1,
        ["association 1", "association 2"]
    );

    let mut efface = relu.document;
    efface.entites[0].commentaire.clear();
    let (octets, avertissements) = loo_write::serialize(&efface);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse commentaire effacé");
    assert_eq!(relu.document.entites[0].commentaire, "");
    assert!(relu.document.entites[0].textes_loo.as_ref().unwrap().slot2_csl1.is_empty());
}

#[test]
fn ancien_json_sans_textes_et_commentaires_reste_valide() {
    let doc = document();
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    let racine = valeur.as_object_mut().unwrap();
    for cle in ["entites", "associations"] {
        for objet in racine.get_mut(cle).unwrap().as_array_mut().unwrap() {
            let objet = objet.as_object_mut().unwrap();
            objet.remove("textes_loo");
            objet.remove("commentaire");
        }
    }
    let ancien: Document = serde_json::from_value(valeur).expect("ancien JSON document");
    assert!(ancien.entites.iter().all(|e| e.textes_loo.is_none() && e.commentaire.is_empty()));
    assert!(ancien.associations.iter().all(|a| a.textes_loo.is_none() && a.commentaire.is_empty()));
}
