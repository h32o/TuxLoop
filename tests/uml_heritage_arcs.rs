//! Préservation des chaînes `CDrawArcHeritageUML` autonomes.
//! Preuve Wine : scratchpad/uml_view_experiment/Looping1_UML_saved.loo.

use tuxloop::domain::model::{
    chaine_geometrie_relative, ArcChainLoo, ArcProprietaireLoo, Cible, Document, Formalisme, SgbD,
    Selection,
};
use tuxloop::infra::{loo, loo_write};
use std::collections::HashMap;

const AVERTISSEMENT_GENERIQUE: &str =
    "SGBD « Générique » sans mode original équivalent : mode brut 0 conservé avec avertissement";

const SENTINELLE_UML: [u8; 14] = [
    0x01, 0x00, 0xF1, 0xD8, 0xFF, 0xFF, 0xF1, 0xD8, 0xFF, 0xFF, 0, 0, 0, 0,
];

#[derive(Debug, PartialEq)]
enum ProprietaireSem {
    Entite(String),
    Heritage(String),
    Segment(usize),
    Triangle,
    Inconnu(i32),
}

#[derive(Debug, PartialEq)]
struct RecordSem {
    classe: String,
    corps_hors_id: Vec<u8>,
    liens: [Option<usize>; 5],
    proprietaire: ProprietaireSem,
    arc_point: Option<[i32; 2]>,
    arc_extra: Option<[u8; 14]>,
}

fn parse_fichier(rel: &str) -> Document {
    let path = format!("{}/tests/fixtures/{}", env!("CARGO_MANIFEST_DIR"), rel);
    let octets = std::fs::read(&path).unwrap_or_else(|e| panic!("lecture {path} : {e}"));
    loo::parse(&octets).unwrap_or_else(|e| panic!("parse {rel} : {e}")).document
}

fn round_trip(doc: &Document) -> Document {
    let (octets, avertissements) = loo_write::serialize(doc);
    let inattendus: Vec<_> = avertissements.iter()
        .filter(|avertissement| avertissement.as_str() != AVERTISSEMENT_GENERIQUE)
        .collect();
    assert!(inattendus.is_empty(), "{avertissements:?}");
    let nombre_generique = avertissements.iter()
        .filter(|avertissement| avertissement.as_str() == AVERTISSEMENT_GENERIQUE)
        .count();
    let attendu = if doc.sgbd == SgbD::Generique { 1 } else { 0 };
    assert_eq!(nombre_generique, attendu, "{avertissements:?}");
    loo::parse(&octets).expect("re-parse chaînes UML").document
}

fn chaine_sem(doc: &Document, chain: &ArcChainLoo) -> Vec<RecordSem> {
    let index: HashMap<i32, usize> = chain.records.iter().enumerate()
        .map(|(i, rec)| (rec.id, i))
        .collect();
    chain.records.iter().map(|rec| {
        let liens = rec.block[..5].iter().map(|&id| {
            if id == 0 { None } else { Some(index[&id]) }
        }).collect::<Vec<_>>().try_into().unwrap();
        let proprietaire = match rec.proprietaire {
            ArcProprietaireLoo::Entite(id) => ProprietaireSem::Entite(
                doc.entite(id).map(|e| e.nom.clone()).unwrap_or_else(|| format!("#{id}"))),
            ArcProprietaireLoo::Heritage(id) => ProprietaireSem::Heritage(
                doc.heritages.iter().find(|h| h.id == id)
                    .map(|h| h.nom.clone()).unwrap_or_else(|| format!("#{id}"))),
            ArcProprietaireLoo::Segment(id) => ProprietaireSem::Segment(index[&id]),
            ArcProprietaireLoo::Triangle => ProprietaireSem::Triangle,
            ArcProprietaireLoo::Inconnu(id) => ProprietaireSem::Inconnu(id),
        };
        let corps_hors_id = rec.corps[..100].iter()
            .chain(rec.corps[104..].iter())
            .copied()
            .collect();
        RecordSem {
            classe: rec.classe.clone(),
            corps_hors_id,
            liens,
            proprietaire,
            arc_point: rec.arc_point,
            arc_extra: rec.arc_extra,
        }
    }).collect()
}

fn document_sem(doc: &Document) -> Vec<Vec<RecordSem>> {
    doc.chaines_arc_uml_loo.iter().map(|chain| chaine_sem(doc, chain)).collect()
}

fn compte_arcs(doc: &Document, classe: &str) -> usize {
    let semantique = doc.heritages.iter()
        .flat_map(|h| h.liens_enfants.iter())
        .filter_map(|p| p.chain_loo.as_ref())
        .flat_map(|chain| chain.records.iter())
        .filter(|rec| rec.classe == classe)
        .count();
    let autonome = doc.chaines_arc_uml_loo.iter()
        .flat_map(|chain| chain.records.iter())
        .filter(|rec| rec.classe == classe)
        .count();
    semantique + autonome
}

#[test]
fn chaines_uml_autonomes_survivent_au_round_trip() {
    let original = parse_fichier("scratchpad/uml_view_experiment/Looping1_UML_saved.loo");
    assert_eq!(original.chaines_arc_uml_loo.len(), 4);
    assert!(original.chaines_arc_uml_loo.iter().all(|chain| chain.records.len() == 2));
    assert_eq!(compte_arcs(&original, "CDrawArcHeritageUML"), 8);
    assert_eq!(compte_arcs(&original, "CDrawArcHeritage"), 6);
    for rec in original.chaines_arc_uml_loo.iter().flat_map(|chain| chain.records.iter()) {
        assert_eq!(rec.block[..3], [0, 0, 0], "slots UML inventés");
        assert_eq!(rec.arc_extra, Some(SENTINELLE_UML));
    }

    let attendu = document_sem(&original);
    let relu = round_trip(&original);
    assert_eq!(relu.chaines_arc_uml_loo.len(), 4);
    assert_eq!(compte_arcs(&relu, "CDrawArcHeritageUML"), 8);
    assert_eq!(compte_arcs(&relu, "CDrawArcHeritage"), 6);
    assert_eq!(document_sem(&relu), attendu);
}

#[test]
fn mcd_original_ne_genere_pas_de_chaines_uml() {
    let original = parse_fichier("loo samples/Looping1.loo");
    assert!(original.chaines_arc_uml_loo.is_empty());
    let relu = round_trip(&original);
    assert!(relu.chaines_arc_uml_loo.is_empty());
    assert_eq!(compte_arcs(&relu, "CDrawArcHeritageUML"), 0);
}

#[test]
fn presse_papiers_remappe_les_proprietaires_uml() {
    let doc = parse_fichier("scratchpad/uml_view_experiment/Looping1_UML_saved.loo");
    let mut selection = Selection::default();
    selection.tout_selectionner(&doc);
    let extrait = doc.extraire(&selection);
    assert_eq!(extrait.chaines_arc_uml_loo.len(), 4);

    let mut cible = Document::neuf();
    cible.suivant_id = 1000;
    let collee = cible.coller(&extrait, 0.0, 0.0).expect("collage des chaînes UML");
    assert_eq!(cible.chaines_arc_uml_loo.len(), 4);
    for rec in cible.chaines_arc_uml_loo.iter().flat_map(|chain| chain.records.iter()) {
        match rec.proprietaire {
            ArcProprietaireLoo::Entite(id) => {
                assert!(id >= 1000 && collee.entites.contains(&id));
            }
            ArcProprietaireLoo::Heritage(id) => {
                assert!(id >= 1000 && collee.heritages.contains(&id));
            }
            ArcProprietaireLoo::Segment(_) => {}
            _ => panic!("propriétaire UML non remappé : {:?}", rec.proprietaire),
        }
    }
    let relu = round_trip(&cible);
    assert_eq!(relu.chaines_arc_uml_loo.len(), 4);
    assert_eq!(compte_arcs(&relu, "CDrawArcHeritageUML"), 8);
}

#[test]
fn suppression_retire_les_chaines_uml_orphelines() {
    let mut doc = parse_fichier("scratchpad/uml_view_experiment/Looping1_UML_saved.loo");
    let enfant = doc.entites.iter().find(|e| e.nom == "MAITRE_DE_STAGE").unwrap().id;
    let mut selection = Selection::default();
    selection.entites.insert(enfant);
    doc.supprimer(&selection);

    assert_eq!(doc.chaines_arc_uml_loo.len(), 2);
    for rec in doc.chaines_arc_uml_loo.iter().flat_map(|chain| chain.records.iter()) {
        match rec.proprietaire {
            ArcProprietaireLoo::Entite(id) => {
                assert_ne!(id, enfant);
                assert!(doc.entite(id).is_some());
            }
            ArcProprietaireLoo::Heritage(id) => {
                assert!(doc.heritages.iter().any(|h| h.id == id));
            }
            ArcProprietaireLoo::Segment(_) => {}
            _ => panic!("propriétaire orphelin : {:?}", rec.proprietaire),
        }
    }
}

fn stats_chaines_mcd(doc: &Document) -> (usize, usize) {
    let records: Vec<_> = doc.heritages.iter()
        .flat_map(|h| h.liens_enfants.iter())
        .filter_map(|p| p.chain_loo.as_ref())
        .flat_map(|chain| chain.records.iter())
        .collect();
    let slots_nuls = records.iter().filter(|rec| {
        rec.classe == "CDrawArcHeritage" && rec.block[..3] == [0, 0, 0]
    }).count();
    (records.len(), slots_nuls)
}

#[test]
fn normalisation_mcd_complete_les_trois_arcs_terminaux_sans_slots() {
    let original = parse_fichier("loo samples/MCD_CTF_original.loo");
    let (avant, slots_nuls) = stats_chaines_mcd(&original);
    assert_eq!(slots_nuls, 3);

    let relu = round_trip(&original);
    let (apres, slots_nuls_apres) = stats_chaines_mcd(&relu);
    assert_eq!(slots_nuls_apres, 0);
    assert_eq!(apres, avant + 9);
}

#[test]
fn chaines_autonomes_absolues_ne_survivent_pas_a_un_proprietaire_translate() {
    let mut doc = parse_fichier("scratchpad/uml_view_experiment/Looping1_UML_saved.loo");
    assert_eq!(doc.heritages.len(), 1);
    assert_eq!(doc.chaines_arc_uml_loo.len(), 4);
    let autonomes = doc.chaines_arc_uml_loo.clone();
    doc.chaines_arc_uml_loo.clear();
    let id = doc.heritages[0].id;
    assert!(doc.deplacer_cible(Cible::Heritage(id), 3.0, 4.0, Formalisme::Mcd));
    doc.chaines_arc_uml_loo = autonomes;
    let bloquees: Vec<bool> = doc.chaines_arc_uml_loo.iter().map(|chain| {
        !chaine_geometrie_relative(chain) && chain.records.iter().any(|rec| {
            rec.proprietaire == ArcProprietaireLoo::Heritage(id)
        })
    }).collect();
    assert_eq!(bloquees, [true, false, false, true]);
    let nombre_bloquees = bloquees.iter().filter(|&&b| b).count();

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert_eq!(
        avertissements.iter()
            .filter(|w| w.contains("chaîne UML autonome") && w.contains("coordonnées absolues"))
            .count(),
        nombre_bloquees,
        "{avertissements:?}"
    );

    let mut generique = doc.clone();
    generique.heritages[0].rect_loo = None;
    generique.chaines_arc_uml_loo = generique.chaines_arc_uml_loo.iter().enumerate()
        .filter(|(index, _)| !bloquees[*index])
        .map(|(_, chain)| chain.clone())
        .collect();
    let (attendu, _) = loo_write::serialize(&generique);
    assert_eq!(octets, attendu, "une chaîne UML absolue a été rejouée sans translation");
}

#[test]
fn collage_non_nul_invalide_toutes_les_chaines_autonomes_absolues() {
    let source = parse_fichier("scratchpad/uml_view_experiment/Looping1_UML_saved.loo");
    let mut selection = Selection::default();
    selection.tout_selectionner(&source);
    let mut extrait = source.extraire(&selection);
    let mut sans_proprietaire = extrait.chaines_arc_uml_loo[0].clone();
    for rec in &mut sans_proprietaire.records {
        if !matches!(rec.proprietaire, ArcProprietaireLoo::Segment(_)) {
            rec.proprietaire = ArcProprietaireLoo::Inconnu(0);
        }
    }
    extrait.chaines_arc_uml_loo.push(sans_proprietaire);

    let mut cible = Document::neuf();
    cible.coller(&extrait, 10.0, 20.0).expect("collage UML non nul");
    assert_eq!(cible.chaines_arc_uml_loo.len(), 5);
    assert!(cible.chaines_arc_uml_loo.iter().all(|chain| chain.geometrie_invalidee));
    assert!(cible.chaines_arc_uml_loo.iter().all(|chain| !chaine_geometrie_relative(chain)));
    assert!(cible.heritages.iter().flat_map(|h| &h.liens_enfants)
        .filter_map(|p| p.chain_loo.as_ref())
        .all(chaine_geometrie_relative));

    let (octets, avertissements) = loo_write::serialize(&cible);
    assert_eq!(
        avertissements.iter()
            .filter(|w| w.contains("chaîne UML autonome") && w.contains("coordonnées absolues"))
            .count(),
        5,
        "{avertissements:?}"
    );
    let mut generique = cible.clone();
    generique.chaines_arc_uml_loo.clear();
    let (attendu, _) = loo_write::serialize(&generique);
    assert_eq!(octets, attendu, "une chaîne autonome absolue a survécu au collage non nul");
}

#[test]
fn redimensionnement_invalide_une_chaine_liee_seulement_a_l_entite() {
    let mut doc = parse_fichier("scratchpad/uml_view_experiment/Looping1_UML_saved.loo");
    let index = doc.chaines_arc_uml_loo.iter().position(|chain| {
        chain.records.iter().any(|rec| matches!(rec.proprietaire, ArcProprietaireLoo::Entite(_)))
            && chain.records.iter().all(|rec| !matches!(rec.proprietaire, ArcProprietaireLoo::Heritage(_)))
    }).expect("chaîne liée seulement à une entité");
    let entite_id = doc.chaines_arc_uml_loo[index].records.iter().find_map(|rec| {
        match rec.proprietaire {
            ArcProprietaireLoo::Entite(id) => Some(id),
            _ => None,
        }
    }).unwrap();
    let entite = doc.entite(entite_id).unwrap();
    let (x, largeur) = (entite.x, entite.largeur);
    assert!(!doc.chaines_arc_uml_loo[index].geometrie_invalidee);
    assert!(doc.redimensionner_cible(Cible::Entite(entite_id), x, largeur + 5.0));
    assert!(doc.chaines_arc_uml_loo[index].geometrie_invalidee);
}
