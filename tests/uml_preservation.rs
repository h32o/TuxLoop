//! Préservation des boîtes `CDrawEntiteUML` et de leur relation parente.

use tuxloop::domain::iogen::{mld_textuel, script_ldd};
use tuxloop::domain::model::{Document, Entite, Selection};
use tuxloop::infra::{loo, loo_write};

fn parse_fichier(rel: &str) -> Document {
    let path = format!("{}/tests/fixtures/{}", env!("CARGO_MANIFEST_DIR"), rel);
    let octets = std::fs::read(&path).unwrap_or_else(|e| panic!("lecture {path} : {e}"));
    loo::parse(&octets).unwrap_or_else(|e| panic!("parse {rel} : {e}")).document
}

fn round_trip(doc: &Document) -> Document {
    let (octets, avertissements) = loo_write::serialize(doc);
    assert!(!avertissements.iter().any(|w| w.contains("boîte UML")), "{avertissements:?}");
    loo::parse(&octets).expect("re-parse UML").document
}

fn boites_uml(doc: &Document) -> Vec<&Entite> {
    doc.entites.iter().filter(|e| e.uml_loo.is_some()).collect()
}

fn rect(e: &Entite) -> [i32; 4] {
    [
        e.x as i32,
        e.y as i32,
        e.x as i32 + e.largeur as i32,
        e.y as i32 + e.hauteur_externe(),
    ]
}

fn verifie_cassure(doc: &Document) {
    assert_eq!(boites_uml(doc).len(), 2);
    for (nom, attendu, n_rubriques) in [
        ("stocker", [2600, 1125, 2779, 1236], 4),
        ("catalogue", [1512, 1729, 1646, 1821], 3),
    ] {
        let e = doc.entites.iter()
            .find(|e| e.nom == nom && e.uml_loo.is_some())
            .unwrap_or_else(|| panic!("boîte UML {nom} absente"));
        assert_eq!(rect(e), attendu, "rect de {nom}");
        assert_eq!(e.rubriques.len(), n_rubriques);
        let uml = e.uml_loo.as_ref().unwrap();
        assert_eq!(uml.flags, 0);
        assert_eq!(uml.troisieme_csl1, [String::new()]);
        let parent = uml.parent.expect("relation parente");
        assert_eq!(doc.association(parent).map(|a| a.nom.as_str()), Some(nom));
    }
}

#[test]
fn cassure_uml_survit_au_round_trip() {
    let original = parse_fichier("loo samples/cassure_example.loo");
    verifie_cassure(&original);
    let relu = round_trip(&original);
    verifie_cassure(&relu);
}

#[test]
fn troisieme_texte_et_geometrie_des_autres_originaux() {
    let simplifie = parse_fichier("loo samples/mcd_simplifie.loo");
    assert_eq!(boites_uml(&simplifie).len(), 2);
    for e in boites_uml(&simplifie) {
        assert_eq!(e.uml_loo.as_ref().unwrap().troisieme_csl1, [String::new()]);
        assert_eq!(e.hauteur_externe(), 77);
    }
    let simplifie_relu = round_trip(&simplifie);
    assert_eq!(boites_uml(&simplifie_relu).len(), 2);
    for e in boites_uml(&simplifie_relu) {
        assert_eq!(e.uml_loo.as_ref().unwrap().troisieme_csl1, [String::new()]);
        assert_eq!(e.hauteur_externe(), 77);
    }

    let ligue = parse_fichier("loo samples/mcd_ligue_football.loo");
    let boites = boites_uml(&ligue);
    assert_eq!(boites.len(), 1);
    let e = boites[0];
    assert_eq!(e.nom, "APPARTENIR");
    assert_eq!(rect(e), [690, 410, 852, 471]);
    assert!(e.uml_loo.as_ref().unwrap().troisieme_csl1.is_empty());
    let parent = e.uml_loo.as_ref().unwrap().parent.unwrap();
    assert_eq!(ligue.association(parent).map(|a| a.nom.as_str()), Some("APPARTENIR"));

    let ligue_relu = round_trip(&ligue);
    let boites = boites_uml(&ligue_relu);
    assert_eq!(boites.len(), 1);
    assert_eq!(rect(boites[0]), [690, 410, 852, 471]);
    assert!(boites[0].uml_loo.as_ref().unwrap().troisieme_csl1.is_empty());
}

#[test]
fn iogen_ne_duplique_pas_les_boites_uml() {
    let doc = parse_fichier("loo samples/cassure_example.loo");
    let script = script_ldd(&doc);
    assert_eq!(script.matches("CREATE TABLE STOCKER ").count(), 1, "{script}");
    assert_eq!(script.matches("CREATE TABLE CATALOGUE ").count(), 1, "{script}");
    let mld = mld_textuel(&doc);
    assert_eq!(mld.matches("STOCKER (").count(), 1, "{mld}");
    assert_eq!(mld.matches("CATALOGUE (").count(), 1, "{mld}");
}

#[test]
fn presse_papiers_uml_remappe_le_parent() {
    let doc = parse_fichier("loo samples/cassure_example.loo");
    let e = doc.entites.iter().find(|e| e.nom == "stocker" && e.uml_loo.is_some()).unwrap();
    let ancien_parent = e.uml_loo.as_ref().unwrap().parent.unwrap();
    let mut selection = Selection::default();
    selection.entites.insert(e.id);
    let extrait = doc.extraire(&selection);
    assert!(extrait.associations.iter().any(|a| a.id == ancien_parent));

    let mut cible = Document::neuf();
    cible.coller(&extrait, 10.0, 20.0).expect("collage UML valide");
    let collee = cible.entites.iter()
        .find(|e| e.nom == "stocker" && e.uml_loo.is_some())
        .expect("boîte UML collée");
    let nouveau_parent = collee.uml_loo.as_ref().unwrap().parent.expect("parent remappé");
    assert_ne!(nouveau_parent, ancien_parent);
    assert_eq!(cible.association(nouveau_parent).map(|a| a.nom.as_str()), Some("stocker"));
}

fn couple_uml(doc: &Document, nom: &str) -> (u32, u32) {
    let e = doc.entites.iter()
        .find(|e| e.nom == nom && e.uml_loo.is_some())
        .unwrap_or_else(|| panic!("boîte UML {nom} absente"));
    (e.id, e.uml_loo.as_ref().unwrap().parent.expect("relation parente"))
}

#[test]
fn suppression_directe_d_une_boite_uml_est_refusee() {
    let mut doc = parse_fichier("loo samples/cassure_example.loo");
    let (boite, parent) = couple_uml(&doc, "stocker");
    let mut selection = Selection::default();
    selection.entites.insert(boite);

    doc.supprimer(&selection);
    assert!(doc.entite(boite).is_some());
    assert!(doc.association(parent).is_some());
}

#[test]
fn suppression_de_la_relation_emporte_sa_boite_uml() {
    let mut doc = parse_fichier("loo samples/cassure_example.loo");
    let (boite, parent) = couple_uml(&doc, "stocker");
    let mut selection = Selection::default();
    selection.associations.insert(parent);

    doc.supprimer(&selection);
    assert!(doc.entite(boite).is_none());
    assert!(doc.association(parent).is_none());

    let relu = round_trip(&doc);
    assert!(!relu.entites.iter().any(|e| e.nom == "stocker" && e.uml_loo.is_some()));
    assert!(!relu.associations.iter().any(|a| a.nom == "stocker"));
}

#[test]
fn presse_papiers_depuis_la_relation_emporte_sa_boite() {
    let doc = parse_fichier("loo samples/cassure_example.loo");
    let (boite, parent) = couple_uml(&doc, "stocker");
    let mut selection = Selection::default();
    selection.associations.insert(parent);
    let extrait = doc.extraire(&selection);
    assert!(extrait.entites.iter().any(|e| e.id == boite));

    let mut cible = Document::neuf();
    cible.coller(&extrait, 0.0, 0.0).expect("collage relation/boîte");
    let collee = cible.entites.iter()
        .find(|e| e.nom == "stocker" && e.uml_loo.is_some())
        .expect("boîte collée depuis sa relation");
    let nouveau_parent = collee.uml_loo.as_ref().unwrap().parent.unwrap();
    assert_eq!(cible.association(nouveau_parent).map(|a| a.nom.as_str()), Some("stocker"));
    assert_eq!(cible.entites.iter().filter(|e| {
        e.uml_loo.as_ref().and_then(|u| u.parent) == Some(nouveau_parent)
    }).count(), 1);
}

#[test]
fn collage_sans_parent_est_refuse_sans_mutation() {
    let doc = parse_fichier("loo samples/cassure_example.loo");
    let (boite, _) = couple_uml(&doc, "stocker");
    let mut selection = Selection::default();
    selection.entites.insert(boite);
    let mut extrait = doc.extraire(&selection);
    extrait.associations.clear();

    let mut cible = Document::neuf();
    cible.ajouter_entite(50.0, 50.0);
    let avant = cible.clone();
    let erreur = cible.coller(&extrait, 0.0, 0.0).unwrap_err();
    assert!(erreur.contains("relation parente"), "{erreur}");
    assert_eq!(cible, avant);
}

#[test]
fn hauteur_bande_distigue_entite_ordinaire_et_boite_uml() {
    let mut doc = parse_fichier("loo samples/cassure_example.loo");
    doc.hauteur_entete_uml = 42;
    let ordinaire = doc.entites.iter().find(|e| e.uml_loo.is_none()).unwrap();
    let boite = doc.entites.iter().find(|e| e.uml_loo.is_some()).unwrap();

    assert_eq!(doc.hauteur_entete_pour(ordinaire), 30);
    assert_eq!(doc.hauteur_entete_pour(boite), 42);
}
