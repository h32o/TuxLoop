//! Préservation des textes attachés aux tracés et Crayons.
//! Oracle original : scratchpad/wine_normalization/cases/p9_probe_proton_retry.

use std::collections::HashSet;
use std::fmt::Write;
use tuxloop::domain::model::{
    Cible, Document, Formalisme, Illustration, SgbD, Selection, SommetTextesLoo, TexteAttacheLoo,
};
use tuxloop::infra::{loo, loo_write};

const AVERTISSEMENT_GENERIQUE: &str =
    "SGBD « Générique » sans mode original équivalent : mode brut 0 conservé avec avertissement";

fn p9() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/loo samples/p9_probe.loo",
    ))
    .expect("lecture p9_probe.loo")
}

fn attachements(
    illustration: &Illustration,
) -> Option<(&'static str, usize, &[SommetTextesLoo])> {
    match illustration {
        Illustration::Ligne { points, textes_attaches, .. } => {
            Some(("CDrawTrait", points.len(), textes_attaches))
        }
        Illustration::Fleche { points, textes_attaches, .. } => {
            Some(("CDrawFleche", points.len(), textes_attaches))
        }
        Illustration::Crayon { textes_attaches, .. } => {
            Some(("CDrawCrayon", 1, textes_attaches))
        }
        _ => None,
    }
}

fn points(illustration: &Illustration) -> Option<&[[f32; 2]]> {
    match illustration {
        Illustration::Ligne { points, .. }
        | Illustration::Fleche { points, .. }
        | Illustration::Crayon { points, .. } => Some(points),
        _ => None,
    }
}

fn verifier_round_trip(document: &Document) {
    let (stats, empreinte) = analyser(document);
    let points_avant: Vec<Vec<[f32; 2]>> = document.illustrations.iter()
        .filter_map(|illustration| points(illustration).map(|p| p.to_vec()))
        .collect();
    let (octets, avertissements) = loo_write::serialize(document);
    let inattendus: Vec<_> = avertissements.iter()
        .filter(|avertissement| avertissement.as_str() != AVERTISSEMENT_GENERIQUE)
        .collect();
    assert!(inattendus.is_empty(), "{avertissements:?}");
    let nombre_generique = avertissements.iter()
        .filter(|avertissement| avertissement.as_str() == AVERTISSEMENT_GENERIQUE)
        .count();
    let attendu = if document.sgbd == SgbD::Generique { 1 } else { 0 };
    assert_eq!(nombre_generique, attendu, "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse opération");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    let (stats_relus, empreinte_relue) = analyser(&relu.document);
    assert_eq!(stats_relus, stats);
    assert_eq!(empreinte_relue, empreinte);
    let points_apres: Vec<Vec<[f32; 2]>> = relu.document.illustrations.iter()
        .filter_map(|illustration| points(illustration).map(|p| p.to_vec()))
        .collect();
    assert_eq!(points_apres, points_avant);
}

#[derive(Debug, Default, PartialEq)]
struct Statistiques {
    total: usize,
    hors_tete: usize,
    trait_textes: usize,
    fleche_textes: usize,
    crayon_textes: usize,
    trait_proprietaires: usize,
    fleche_proprietaires: usize,
    crayon_proprietaires: usize,
}

fn hex(octets: &[u8]) -> String {
    let mut sortie = String::with_capacity(octets.len() * 2);
    for octet in octets {
        write!(&mut sortie, "{octet:02x}").unwrap();
    }
    sortie
}

fn analyser(document: &Document) -> (Statistiques, Vec<String>) {
    let mut stats = Statistiques::default();
    let mut empreinte = Vec::new();
    let mut ids_proprietaires = HashSet::new();
    let mut ids_textes = HashSet::new();

    for illustration in &document.illustrations {
        let Some((classe, nombre_attendu, groupes)) = attachements(illustration) else {
            continue;
        };
        if groupes.is_empty() { continue; }
        assert_eq!(groupes.len(), nombre_attendu, "groupes {classe}");
        for (index, groupe) in groupes.iter().enumerate() {
            assert!(ids_proprietaires.insert(groupe.proprietaire_id));
            let mut textes_hors_tete = 0;
            for slot in 0..3 {
                let Some(texte) = groupe.slots[slot].as_ref() else { continue };
                assert_eq!(texte.version, 51);
                assert_eq!(texte.block[5], groupe.proprietaire_id);
                assert!(texte.block[..5].iter().all(|&v| v == 0));
                assert!(ids_textes.insert(texte.id));
                assert!(texte.corps.len() >= 104);

                stats.total += 1;
                let hors_tete = classe == "CDrawCrayon" || index > 0;
                if hors_tete {
                    stats.hors_tete += 1;
                    textes_hors_tete += 1;
                    match classe {
                        "CDrawTrait" => stats.trait_textes += 1,
                        "CDrawFleche" => stats.fleche_textes += 1,
                        "CDrawCrayon" => stats.crayon_textes += 1,
                        _ => unreachable!(),
                    }
                }
                let corps_hors_id: Vec<u8> = texte.corps[..100].iter()
                    .chain(texte.corps[104..].iter())
                    .copied()
                    .collect();
                empreinte.push(format!(
                    "{classe}:{index}:{slot}:{}",
                    hex(&corps_hors_id),
                ));
            }
            if textes_hors_tete > 0 {
                match classe {
                    "CDrawTrait" => stats.trait_proprietaires += 1,
                    "CDrawFleche" => stats.fleche_proprietaires += 1,
                    "CDrawCrayon" => stats.crayon_proprietaires += 1,
                    _ => unreachable!(),
                }
            }
        }
    }
    assert!(ids_proprietaires.is_disjoint(&ids_textes));
    empreinte.sort();
    (stats, empreinte)
}

fn stats_p9() -> Statistiques {
    Statistiques {
        total: 96,
        hors_tete: 75,
        trait_textes: 24,
        fleche_textes: 39,
        crayon_textes: 12,
        trait_proprietaires: 8,
        fleche_proprietaires: 13,
        crayon_proprietaires: 4,
    }
}

#[test]
fn p9_textes_attaches_survivent_au_round_trip() {
    let original = loo::parse(&p9()).expect("parse p9");
    assert!(original.avertissements.is_empty(), "{:?}", original.avertissements);
    let (stats, empreinte) = analyser(&original.document);
    assert_eq!(stats, stats_p9());
    assert_eq!(stats.total - stats.hors_tete, 21, "textes de tête capturés");

    let (octets, avertissements) = loo_write::serialize(&original.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse p9");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    let (stats_relus, empreinte_relue) = analyser(&relu.document);
    assert_eq!(stats_relus, stats_p9());
    assert_eq!(empreinte_relue, empreinte, "corps et topologie des textes");
}

#[test]
fn json_sans_métadonnée_brute_reste_valide() {
    let illustration = Illustration::Ligne {
        id: 7,
        points: vec![[0.0, 0.0], [10.0, 10.0]],
        textes_attaches: Vec::new(),
    };
    let json = serde_json::to_string(&illustration).expect("sérialisation JSON");
    assert!(!json.contains("textes_attaches"));
    let relu: Illustration = serde_json::from_str(&json).expect("ancien JSON");
    match relu {
        Illustration::Ligne { textes_attaches, .. } => assert!(textes_attaches.is_empty()),
        _ => panic!("variante modifiée"),
    }
}

#[test]
fn déplacement_et_collage_conservent_les_textes_attaches() {
    let document = loo::parse(&p9()).expect("parse p9").document;
    let source = document.illustrations.iter()
        .find(|illustration| {
            attachements(illustration)
                .map(|(_, _, groupes)| !groupes.is_empty())
                .unwrap_or(false)
        })
        .expect("illustration avec textes attachés");
    let id = source.id();
    let attendus = attachements(source).unwrap().2.to_vec();
    let points_attendus = points(source).unwrap().to_vec();

    let mut selection = Selection::default();
    selection.illustrations.insert(id);
    let extrait = document.extraire(&selection);
    let mut cible = Document::neuf();
    cible.coller(&extrait, 12.0, 34.0).expect("collage");
    assert_eq!(cible.illustrations.len(), 1);
    assert_eq!(attachements(&cible.illustrations[0]).unwrap().2, attendus);
    for (avant, apres) in points_attendus.iter().zip(points(&cible.illustrations[0]).unwrap()) {
        assert_eq!(apres[0], avant[0] + 12.0);
        assert_eq!(apres[1], avant[1] + 34.0);
    }
    verifier_round_trip(&cible);

    let mut deplace = document;
    assert!(deplace.deplacer_cible(Cible::Illustration(id), 12.0, 34.0, Formalisme::Mcd));
    let source_deplacee = deplace.illustrations.iter()
        .find(|illustration| illustration.id() == id)
        .unwrap();
    assert_eq!(attachements(source_deplacee).unwrap().2, attendus);
    for (avant, apres) in points_attendus.iter().zip(points(source_deplacee).unwrap()) {
        assert_eq!(apres[0], avant[0] + 12.0);
        assert_eq!(apres[1], avant[1] + 34.0);
    }
    verifier_round_trip(&deplace);
}

#[test]
fn crayon_invalide_avertit_la_non_preservation() {
    let texte = TexteAttacheLoo {
        version: 51,
        id: 100,
        corps: vec![0; 170],
        block: [0, 0, 0, 0, 0, 999],
    };
    let mut document = Document::neuf();
    document.illustrations.push(Illustration::Crayon {
        id: 1,
        points: vec![[0.0, 0.0], [1.0, 1.0]],
        textes_attaches: vec![SommetTextesLoo {
            proprietaire_id: 99,
            slots: [Some(texte), None, None],
        }],
    });
    let (octets, avertissements) = loo_write::serialize(&document);
    assert!(
        avertissements.iter().any(|a| a.contains("textes attachés non préservés")),
        "{avertissements:?}",
    );
    assert!(!avertissements.iter().any(|a| a.contains("régénération sémantique")));
    loo::parse(&octets).expect("re-parse du repli Crayon");
}
