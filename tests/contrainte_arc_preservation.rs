//! Préservation des paires CDrawArcContrainte et de leur orientation.
//! Oracle : save Proton original Escartefigue et census par propriétaire.

use std::collections::HashMap;
use tuxloop::domain::model::{
    ContrainteArcProprietaireLoo, ContrainteArcRecordLoo, ContrainteArcsLoo,
    ContrainteCibleGenreLoo, Document, Illustration, Selection,
};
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

fn contrainte<'a>(doc: &'a Document, nom: &str) -> &'a Illustration {
    doc.illustrations.iter()
        .find(|ill| matches!(ill, Illustration::Contrainte { nom: n, .. } if n == nom))
        .unwrap_or_else(|| panic!("contrainte {nom} absente"))
}

fn contrainte_mut<'a>(doc: &'a mut Document, nom: &str) -> &'a mut Illustration {
    doc.illustrations.iter_mut()
        .find(|ill| matches!(ill, Illustration::Contrainte { nom: n, .. } if n == nom))
        .unwrap_or_else(|| panic!("contrainte {nom} absente"))
}

fn arcs(ill: &Illustration) -> &ContrainteArcsLoo {
    match ill {
        Illustration::Contrainte { arcs_loo: Some(arcs), .. } => arcs,
        _ => panic!("arcs bruts de contrainte absents"),
    }
}

fn code_genre(genre: ContrainteCibleGenreLoo) -> u8 {
    match genre {
        ContrainteCibleGenreLoo::Entite => 0,
        ContrainteCibleGenreLoo::Association => 1,
    }
}

fn code_proprietaire(proprietaire: ContrainteArcProprietaireLoo) -> u8 {
    match proprietaire {
        ContrainteArcProprietaireLoo::Contrainte => 0,
        ContrainteArcProprietaireLoo::Cible => 1,
        ContrainteArcProprietaireLoo::Segment(_) => 2,
    }
}

type Signature = (Vec<(String, Vec<u8>)>, Vec<(String, u8, u8, u8)>);

fn nom_cible(doc: &Document, id: u32, genre: ContrainteCibleGenreLoo) -> String {
    match genre {
        ContrainteCibleGenreLoo::Entite => doc.entites.iter()
            .find(|e| e.id == id).map(|e| e.nom.clone()),
        ContrainteCibleGenreLoo::Association => doc.associations.iter()
            .find(|a| a.id == id).map(|a| a.nom.clone()),
    }.unwrap_or_else(|| panic!("cible {id} absente"))
}

/// Compare les charges sans les ids, puis les rôles tête/queue par nom stable.
fn signature(doc: &Document, arcs: &ContrainteArcsLoo) -> Signature {
    let mut corps = Vec::new();
    let mut orientation = Vec::new();
    for chain in &arcs.liens {
        for rec in &chain.records {
            let mut brut = rec.corps.clone();
            brut[100..104].fill(0);
            corps.push((rec.classe.clone(), brut));
        }
        let tete = chain.records.iter()
            .find(|r| r.classe == "CDrawArcContrainte" && r.block[3] == 0)
            .expect("tête de paire");
        let queue = chain.records.iter()
            .find(|r| r.classe == "CDrawArcContrainte" && r.block[4] == 0)
            .expect("queue de paire");
        orientation.push((
            nom_cible(doc, chain.cible.id, chain.cible.genre),
            code_genre(chain.cible.genre),
            code_proprietaire(tete.proprietaire),
            code_proprietaire(queue.proprietaire),
        ));
    }
    corps.sort();
    orientation.sort();
    (corps, orientation)
}

fn assert_signature(obtenu: Signature, attendu: Signature) {
    if obtenu.0 != attendu.0 {
        if obtenu.0.len() != attendu.0.len() {
            panic!("nombre de corps différent : {} != {}", obtenu.0.len(), attendu.0.len());
        }
        for (i, (a, b)) in obtenu.0.iter().zip(&attendu.0).enumerate() {
            if a.0 != b.0 {
                panic!("classe du corps {i} différente : {} != {}", a.0, b.0);
            }
            if a.1 != b.1 {
                let offset = a.1.iter().zip(&b.1).position(|(x, y)| x != y)
                    .unwrap_or(a.1.len().min(b.1.len()));
                panic!(
                    "corps {i} {} : longueurs {}/{} ; offset {offset} : {:?} != {:?}",
                    a.0,
                    a.1.len(),
                    b.1.len(),
                    a.1.get(offset),
                    b.1.get(offset),
                );
            }
        }
    }
    assert_eq!(obtenu.1, attendu.1, "orientation différente");
}

fn par_id(chain: &tuxloop::domain::model::ContrainteArcLienLoo) -> HashMap<i32, &ContrainteArcRecordLoo> {
    chain.records.iter().map(|r| (r.id, r)).collect()
}

fn contient_utf16(rec: &ContrainteArcRecordLoo, texte: &str) -> bool {
    let octets: Vec<u8> = texte.encode_utf16().flat_map(u16::to_le_bytes).collect();
    rec.corps.windows(octets.len()).any(|w| w == octets)
}

#[test]
fn escartefigue_preserve_payloads_et_orientation_des_onze_paires() {
    let doc = document();
    let mut nombre_paires = 0;
    let mut tetes_contrainte = 0;
    let mut tetes_cibles = 0;
    for (nom, attendues) in [("Contrainte 1", 4), ("Contrainte 2", 4), ("Contrainte 4", 3)] {
        let arcs = arcs(contrainte(&doc, nom));
        assert_eq!(arcs.liens.len(), attendues);
        assert_eq!(arcs.semantics.cibles.len(), attendues);
        for chain in &arcs.liens {
            nombre_paires += 1;
            assert_eq!(chain.records.len(), 8);
            let index = par_id(chain);
            let tete = chain.records.iter()
                .find(|r| r.classe == "CDrawArcContrainte" && r.block[3] == 0)
                .expect("tête");
            let queue = chain.records.iter()
                .find(|r| r.classe == "CDrawArcContrainte" && r.block[4] == 0)
                .expect("queue");
            assert!(contient_utf16(index[&tete.block[0]], "A_C"));
            assert!(contient_utf16(index[&queue.block[0]], "???"));
            assert_eq!(index[&tete.block[1]].corps.len(), index[&queue.block[1]].corps.len() + 240);
            for arc in [tete, queue] {
                assert_eq!(u32::from_le_bytes(arc.corps[0..4].try_into().unwrap()), 0x1000);
                assert!(arc.arc_extra.is_some());
            }
            match tete.proprietaire {
                ContrainteArcProprietaireLoo::Contrainte => tetes_contrainte += 1,
                ContrainteArcProprietaireLoo::Cible => {
                    tetes_cibles += 1;
                    assert_eq!(chain.cible.genre, ContrainteCibleGenreLoo::Association);
                }
                ContrainteArcProprietaireLoo::Segment(_) => panic!("tête sans propriétaire externe"),
            }
        }
    }
    assert_eq!(nombre_paires, 11);
    assert_eq!(tetes_contrainte, 8);
    assert_eq!(tetes_cibles, 3);

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse arcs Escartefigue");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    for nom in ["Contrainte 1", "Contrainte 2", "Contrainte 4"] {
        assert_signature(signature(&relu.document, arcs(contrainte(&relu.document, nom))), signature(&doc, arcs(contrainte(&doc, nom))));
    }

    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, second, "second aller-retour non idempotent");
}

#[test]
fn modification_des_liens_invalide_seulement_la_contrainte_concernée() {
    let mut doc = document();
    let avant1 = signature(&doc, arcs(contrainte(&doc, "Contrainte 1")));
    let avant2 = signature(&doc, arcs(contrainte(&doc, "Contrainte 2")));
    let avant4 = signature(&doc, arcs(contrainte(&doc, "Contrainte 4")));
    let retiree = match contrainte_mut(&mut doc, "Contrainte 1") {
        Illustration::Contrainte { liens, .. } => liens.remove(0),
        _ => unreachable!(),
    };

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.iter().any(|w| w.contains("sémantique modifiée")), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse lien modifié");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_ne!(signature(&relu.document, arcs(contrainte(&relu.document, "Contrainte 1"))), avant1);
    assert_eq!(signature(&relu.document, arcs(contrainte(&relu.document, "Contrainte 2"))), avant2);
    assert_eq!(signature(&relu.document, arcs(contrainte(&relu.document, "Contrainte 4"))), avant4);
    match contrainte(&relu.document, "Contrainte 1") {
        Illustration::Contrainte { liens, arcs_loo: Some(arcs), .. } => {
            assert!(!liens.contains(&retiree));
            assert!(!arcs.semantics.cibles.iter().any(|c| c.id == retiree));
        }
        _ => panic!("métadonnées régénérées absentes"),
    }

    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, second);
}

#[test]
fn paire_incomplete_utilise_le_repli_sans_casser_les_autres() {
    let mut doc = document();
    let avant2 = signature(&doc, arcs(contrainte(&doc, "Contrainte 2")));
    match contrainte_mut(&mut doc, "Contrainte 1") {
        Illustration::Contrainte { arcs_loo: Some(arcs), .. } => {
            arcs.liens[0].records.pop();
        }
        _ => unreachable!(),
    }

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.iter().any(|w| w.contains("paire incomplète")), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse après repli");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_eq!(signature(&relu.document, arcs(contrainte(&relu.document, "Contrainte 2"))), avant2);
}

#[test]
fn collage_ne_rejoue_pas_les_arcs_de_l_original() {
    let doc = document();
    let id = match contrainte(&doc, "Contrainte 1") {
        Illustration::Contrainte { id, .. } => *id,
        _ => unreachable!(),
    };
    let mut selection = Selection::default();
    selection.illustrations.insert(id);
    let extrait = doc.extraire(&selection);
    assert!(matches!(&extrait.illustrations[0], Illustration::Contrainte { arcs_loo: Some(_), .. }));

    let mut cible = Document::neuf();
    let collee = cible.coller(&extrait, 10.0, 20.0).expect("collage contrainte");
    let ill = cible.illustrations.iter()
        .find(|i| collee.illustrations.contains(&i.id()))
        .expect("contrainte collée");
    match ill {
        Illustration::Contrainte { arcs_loo, .. } => assert!(arcs_loo.is_none()),
        _ => panic!("variante inattendue"),
    }
}

#[test]
fn ancien_json_sans_arcs_bruts_reste_valide() {
    let doc = document();
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    for ill in valeur.as_object_mut().unwrap()
        .get_mut("illustrations").unwrap().as_array_mut().unwrap()
    {
        if let Some(objet) = ill.get_mut("Contrainte").and_then(|v| v.as_object_mut()) {
            objet.remove("arcs_loo");
        }
    }
    let ancien: Document = serde_json::from_value(valeur).expect("ancien JSON document");
    for ill in &ancien.illustrations {
        if let Illustration::Contrainte { arcs_loo, .. } = ill {
            assert!(arcs_loo.is_none());
        }
    }
}
