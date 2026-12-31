//! Régressions de géométrie : le rectangle .loo est une donnée persistée,
//! pas une formule recalculée à chaque import ou changement de vue.

use tuxloop::domain::model::{Boite, Document, Entite, Rubrique, TypeRubrique};
use tuxloop::infra::{loo, loo_write};

fn parse_fichier(rel: &str) -> Document {
    let path = format!("{}/tests/fixtures/{}", env!("CARGO_MANIFEST_DIR"), rel);
    let octets = std::fs::read(&path).unwrap_or_else(|e| panic!("lecture {path} : {e}"));
    loo::parse(&octets).unwrap_or_else(|e| panic!("parse {rel} : {e}")).document
}

fn round_trip(doc: &Document) -> Document {
    let (octets, _) = loo_write::serialize(doc);
    loo::parse(&octets).expect("re-parse du round-trip").document
}

fn rect(e: &Entite) -> [i32; 4] {
    [
        e.x as i32,
        e.y as i32,
        e.x as i32 + e.largeur as i32,
        e.y as i32 + e.hauteur_externe(),
    ]
}

fn rects(doc: &Document) -> Vec<(String, [i32; 4])> {
    doc.entites.iter().map(|e| (e.nom.clone(), rect(e))).collect()
}

#[test]
fn rectangles_originaux_conserves() {
    for (rel, n_attendu) in [
        ("loo samples/Exercice-entreprise.loo", 3),
        ("loo samples/mcd_geometry.loo", 13),
        ("loo samples/cassure_example.loo", 56),
        ("loo samples/mcd_simplifie.loo", 56),
        ("loo samples/Looping1.loo", 6),
    ] {
        let original = parse_fichier(rel);
        let relu = round_trip(&original);
        assert_eq!(original.entites.len(), n_attendu, "échantillon incomplet : {rel}");
        assert_eq!(relu.entites.len(), n_attendu, "entités perdues pour {rel}");
        assert_eq!(rects(&original), rects(&relu), "rectangles modifiés pour {rel}");
    }
}

#[test]
fn nouvelle_entite_utilise_le_repli_60() {
    let mut doc = Document::neuf();
    doc.ajouter_entite(100.0, 100.0);
    let e = &doc.entites[0];
    assert_eq!(e.hauteur_stockee, None);
    assert_eq!(e.hauteur_externe(), 60);
    assert_eq!(e.boite(true, true).h, 60.0);

    let relu = round_trip(&doc);
    let e = relu.entites.iter().find(|e| e.nom == "Entité 1").expect("entité relue");
    assert_eq!(e.hauteur_stockee, Some(60));
    assert_eq!(e.boite(true, true).h, 60.0);
}

#[test]
fn editions_non_structurelles_et_vue_conservent_la_hauteur() {
    let mut doc = parse_fichier("loo samples/Exercice-entreprise.loo");
    let y_attendu = {
        let e = doc.entites.iter_mut().find(|e| e.nom == "ENTREPRISE").expect("ENTREPRISE");
        assert_eq!(e.hauteur_stockee, Some(200));
        assert_eq!(e.boite(true, true).h, 200.0);
        e.nom = "ENTREPRISE_RENOMMEE".into();
        e.rubriques[0].type_r = TypeRubrique::TexteAsciiVariable;
        e.rubriques[0].taille = Some(40);
        e.y += 37.0;
        assert_eq!(e.boite(true, false).h, 26.0, "repli visuel seul");
        assert_eq!(e.hauteur_stockee, Some(200), "la vue ne doit pas invalider le rect");
        e.y
    };

    let relu = round_trip(&doc);
    let e = relu.entites.iter().find(|e| e.nom == "ENTREPRISE_RENOMMEE").expect("entité relue");
    assert_eq!(e.y, y_attendu);
    assert_eq!(e.hauteur_stockee, Some(200));
    assert_eq!(e.boite(true, true).h, 200.0);
}

#[test]
fn ajout_et_suppression_de_rubrique_invalident_la_hauteur() {
    for suppression in [false, true] {
        let mut doc = parse_fichier("loo samples/Exercice-entreprise.loo");
        let id_rub = doc.next_id();
        {
            let e = doc.entites.iter_mut().find(|e| e.nom == "ENTREPRISE").expect("ENTREPRISE");
            assert_eq!(e.rubriques.len(), 6);
            if suppression {
                e.rubriques.remove(0);
            } else {
                e.rubriques.push(Rubrique::nouveau(id_rub, "NOUVELLE", TypeRubrique::Entier, false));
            }
            e.invalider_hauteur_stockee();
            assert_eq!(e.hauteur_stockee, None);
        }

        // Six rubriques initiales : 7 après ajout, 5 après suppression.
        let attendu = if suppression { 128 } else { 162 };
        assert_eq!(doc.entites.iter().find(|e| e.nom == "ENTREPRISE").unwrap().hauteur_externe(), attendu);
        let relu = round_trip(&doc);
        let e = relu.entites.iter().find(|e| e.nom == "ENTREPRISE").expect("entité relue");
        assert_eq!(e.hauteur_stockee, Some(attendu));
        assert_eq!(e.boite(true, true).h, attendu as f32);
    }
}

#[test]
fn largeur_stockee_sous_80_conservee() {
    let mut doc = Document::neuf();
    doc.ajouter_entite(100.0, 100.0);
    doc.entites[0].largeur = 72.0;
    doc.entites[0].hauteur_stockee = Some(60);

    let relu = round_trip(&doc);
    assert_eq!(relu.entites.len(), 1);
    assert_eq!(relu.entites[0].largeur, 72.0);
}

#[test]
fn boite_pure_est_copiable_cloneable_et_comparable() {
    let a = Boite { x: 1.0, y: 2.0, l: 3.0, h: 4.0 };
    let copie = a;
    let clone = a.clone();
    assert_eq!(a, copie);
    assert_eq!(a, clone);
}
