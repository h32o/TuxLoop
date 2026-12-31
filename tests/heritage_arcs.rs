//! Préservation des paires d'arcs d'héritage et de leurs éléments de rôle.

use tuxloop::domain::model::Document;
use tuxloop::infra::{loo, loo_write};

#[derive(Debug, PartialEq)]
struct PropSem {
    heritage: String,
    entite: String,
    nom_arc: String,
    surtype: bool,
    expression: String,
    lissage: bool,
    afficher: bool,
    suffixer: bool,
    renommer: bool,
    element: Option<Vec<u8>>,
}

fn parse_fichier(rel: &str) -> Document {
    let path = format!("{}/tests/fixtures/{}", env!("CARGO_MANIFEST_DIR"), rel);
    let octets = std::fs::read(&path).unwrap_or_else(|e| panic!("lecture {path} : {e}"));
    loo::parse(&octets).unwrap_or_else(|e| panic!("parse {rel} : {e}")).document
}

fn round_trip(doc: &Document) -> Document {
    let (octets, _) = loo_write::serialize(doc);
    loo::parse(&octets).expect("re-parse arcs").document
}

fn props(doc: &Document) -> Vec<PropSem> {
    let mut out = Vec::new();
    for h in &doc.heritages {
        for p in &h.liens_enfants {
            out.push(PropSem {
                heritage: h.nom.clone(),
                entite: doc.entite(p.entite_id).map(|e| e.nom.clone()).unwrap_or_default(),
                nom_arc: p.nom_arc.clone(),
                surtype: p.surtype,
                expression: p.expression.clone(),
                lissage: p.lissage,
                afficher: p.afficher,
                suffixer: p.suffixer,
                renommer: p.renommer,
                element: p.element_loo.clone(),
            });
        }
    }
    out.sort_by(|a, b| (&a.heritage, &a.entite, &a.nom_arc).cmp(&(&b.heritage, &b.entite, &b.nom_arc)));
    out
}

#[test]
fn noms_et_elements_des_17_arcs_sont_conserves() {
    let original = parse_fichier("loo samples/cassure_example.loo");
    let avant = props(&original);
    assert_eq!(avant.len(), 17);
    assert!(avant.iter().all(|p| p.nom_arc.starts_with("A_H ")));
    assert!(avant.iter().all(|p| p.element.is_some()));
    assert!(avant.iter().any(|p| p.nom_arc == "A_H 1461"));
    assert!(avant.iter().any(|p| p.nom_arc == "A_H 1101"));
    assert_eq!(avant, props(&round_trip(&original)));
}

#[test]
fn edition_invalide_puis_regénère_l_element() {
    let mut doc = parse_fichier("loo samples/cassure_example.loo");
    let nom_arc = doc.heritages[0].liens_enfants[0].nom_arc.clone();
    let ancien_element = props(&doc).into_iter()
        .find(|p| p.nom_arc == nom_arc)
        .and_then(|p| p.element)
        .expect("élément original");
    let afficher_attendu = {
        let p = &mut doc.heritages[0].liens_enfants[0];
        p.afficher = !p.afficher;
        p.invalider_element_loo();
        assert_eq!(p.element_loo, None);
        p.afficher
    };

    let relu = round_trip(&doc);
    let p = props(&relu).into_iter().find(|p| p.nom_arc == nom_arc).expect("prop relue");
    assert_eq!(p.afficher, afficher_attendu);
    let element = p.element.expect("élément régénéré");
    assert_ne!(element, ancien_element, "l'édition doit régénérer l'élément");
}
