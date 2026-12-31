use super::associations::plan_associations;
use super::entites::{patch_parents_uml, plan_entites};
use super::liens::plan_liens;
use super::regular_chain::plan_lien_brut;
use super::super::plan::{Plan, Rec};
use crate::domain::model::*;
use crate::infra::loo;
use std::collections::{BTreeMap, BTreeSet};

fn fixture() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/loo samples/mcd_ctf_regular_chain.loo"
    ))
    .expect("lecture mcd_ctf.loo")
}

fn id(rec: &Rec) -> i32 {
    i32::from_le_bytes(rec.corps[100..104].try_into().unwrap())
}

fn hors_id(corps: &[u8]) -> Vec<u8> {
    corps[..100].iter().chain(corps[104..].iter()).copied().collect()
}

fn plan_pour(doc: &Document) -> (Plan, usize) {
    let mut plan = Plan::new();
    plan_entites(&doc.entites, &mut plan);
    plan_associations(&doc.associations, &mut plan);
    patch_parents_uml(&mut plan);
    let base = plan.records.len();
    plan_liens(&doc.liens, &mut plan);
    (plan, base)
}

fn proprietaire_attendu(rec: &RegularRecordLoo, plan: &Plan, nouveaux: &BTreeMap<i32, i32>) -> i32 {
    match rec.proprietaire {
        RegularLinkOwnerLoo::Entite(eid) => plan.id_entite.iter()
            .find(|(m, _)| *m == eid).map(|(_, l)| *l).unwrap(),
        RegularLinkOwnerLoo::Association(aid) => plan.id_relation.iter()
            .find(|(m, _)| *m == aid).map(|(_, l)| *l).unwrap(),
        RegularLinkOwnerLoo::Segment(ancien) => nouveaux[&ancien],
        RegularLinkOwnerLoo::Aucun => 0,
        RegularLinkOwnerLoo::Inconnu(_) => panic!("propriétaire invalide dans la fixture"),
    }
}

#[test]
fn lower_ctf_preserve_les_29_chaines_et_leurs_completions() {
    let parsed = loo::parse(&fixture()).expect("parse lower CTF");
    assert!(parsed.avertissements.is_empty(), "{:?}", parsed.avertissements);
    let doc = parsed.document;
    assert_eq!(doc.liens.len(), 29);
    assert!(doc.liens.iter().all(|l| l.chain_loo.is_some()));

    let (plan, base) = plan_pour(&doc);
    assert!(plan.avertissements.is_empty(), "{:?}", plan.avertissements);
    let by_id: BTreeMap<i32, &Rec> = plan.records.iter().map(|rec| (id(rec), rec)).collect();
    let mut orientations = 0;
    for rec in plan.records.iter().filter(|rec| rec.classe == "CDrawArc") {
        if rec.block[3] != 0 || rec.block[4] == 0 { continue; }
        let terminal = by_id[&rec.block[4]];
        assert_eq!(by_id[&rec.block[5]].classe, "CDrawRelation");
        assert_eq!(by_id[&terminal.block[5]].classe, "CDrawEntite");
        orientations += 1;
    }
    assert_eq!(orientations, 29);

    let records = &plan.records[base..];
    let mut cursor = 0;
    let mut completions = 0;
    for lien in &doc.liens {
        let chain = lien.chain_loo.as_ref().unwrap();
        let terminal = chain.records.iter().find(|rec| {
            rec.classe == "CDrawArc"
                && rec.block[3] != 0
                && rec.block[4] == 0
                && rec.block[..3] == [0, 0, 0]
        }).expect("terminal nul lower CTF");
        let length = chain.records.len() + 3;
        let slice = &records[cursor..cursor + length];
        let nouveaux: BTreeMap<i32, i32> = chain.records.iter()
            .zip(slice.iter())
            .map(|(raw, rec)| (raw.id, id(rec)))
            .collect();

        for (index, raw) in chain.records.iter().enumerate() {
            let actual = &slice[index];
            assert_eq!(actual.classe, raw.classe.as_str());
            assert_eq!(hors_id(&actual.corps), hors_id(&raw.corps));
            assert_eq!(actual.arc_point, raw.arc_point);
            assert_eq!(actual.arc_extra, raw.arc_extra);
            let terminal_nul = raw.id == terminal.id;
            for k in 0..5 {
                let attendu = if raw.block[k] == 0 { 0 } else { nouveaux[&raw.block[k]] };
                if terminal_nul && k < 3 {
                    assert_ne!(actual.block[k], 0, "slot terminal non complété");
                } else {
                    assert_eq!(actual.block[k], attendu, "slot {} du record {}", k, raw.id);
                }
            }
            assert_eq!(actual.block[5], proprietaire_attendu(raw, &plan, &nouveaux));
        }
        for generated in &slice[chain.records.len()..] {
            assert_eq!(generated.classe, "CDrawTexte");
            assert!(generated.block[..5].iter().all(|&v| v == 0));
            assert_eq!(generated.block[5], nouveaux[&terminal.id]);
        }
        completions += 1;
        cursor += length;
    }
    assert_eq!(cursor, records.len());
    assert_eq!(completions, 29);

    let etiquettes: BTreeSet<String> = doc.liens.iter().map(|lien| {
        let layout = lien.layout_loo.as_ref().unwrap();
        match &layout.etiquette {
            RegularLinkLabelLoo::Texte(texte) => texte.clone(),
            _ => panic!("étiquette lower CTF inattendue"),
        }
    }).collect();
    let attendues: BTreeSet<String> = (1..=32)
        .filter(|n| !matches!(n, 3 | 4 | 5))
        .map(|n| format!("Lien {n}"))
        .collect();
    assert_eq!(etiquettes, attendues);

    let (premier, avertissements) = crate::infra::loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&premier).expect("re-parse lower CTF");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    let (second, avertissements) = crate::infra::loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(premier, second, "second aller-retour non idempotent");
}

#[test]
fn repli_association_inverse_les_points_canoniques() {
    let mut doc = Document::neuf();
    let entite = doc.ajouter_entite(0.0, 0.0);
    let association = doc.ajouter_association(200.0, 0.0);
    doc.ajouter_lien(entite, association);
    doc.liens[0].layout_loo = Some(RegularLinkLayout {
        head_owner: RegularLinkHeadOwnerLoo::Association,
        etiquette: RegularLinkLabelLoo::Texte("Lien 30".into()),
    });
    doc.liens[0].points = vec![[10.0, 20.0], [30.0, 40.0]];

    let (plan, base) = plan_pour(&doc);
    assert!(plan.avertissements.is_empty(), "{:?}", plan.avertissements);
    let arcs: Vec<&Rec> = plan.records[base..].iter()
        .filter(|rec| rec.classe == "CDrawArc")
        .collect();
    assert_eq!(arcs.len(), 4);
    assert_eq!(arcs[1].arc_point, Some([30, 40]));
    assert_eq!(arcs[2].arc_point, Some([10, 20]));
    let by_id: BTreeMap<i32, &Rec> = plan.records.iter().map(|rec| (id(rec), rec)).collect();
    assert_eq!(by_id[&arcs[0].block[5]].classe, "CDrawRelation");
    assert_eq!(by_id[&arcs[3].block[5]].classe, "CDrawEntite");
}

#[test]
fn preflight_invalide_ne_consomme_aucun_id() {
    let mut doc = Document::neuf();
    let entite = doc.ajouter_entite(0.0, 0.0);
    let association = doc.ajouter_association(200.0, 0.0);
    doc.ajouter_lien(entite, association);
    let semantics = doc.liens[0].semantique_loo();
    doc.liens[0].chain_loo = Some(RegularLinkLoo {
        version: 51,
        semantics,
        records: vec![RegularRecordLoo {
            id: 99,
            classe: "CDrawArc".into(),
            corps: vec![0; 170],
            block: [0; 6],
            proprietaire: RegularLinkOwnerLoo::Aucun,
            arc_point: None,
            arc_extra: Some([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        }],
    });

    let mut plan = Plan::new();
    assert!(!plan_lien_brut(&doc.liens[0], &mut plan));
    assert_eq!(plan.next_id, 1);
    assert!(plan.records.is_empty());
    assert!(plan.avertissements.iter().any(|a| a.contains("chaîne brute non préservée")));
}

#[test]
fn ancien_json_et_collage_desactivent_le_brut() {
    let mut doc = Document::neuf();
    let entite = doc.ajouter_entite(0.0, 0.0);
    let association = doc.ajouter_association(200.0, 0.0);
    doc.ajouter_lien(entite, association);
    let json = serde_json::to_string(&doc.liens[0]).expect("JSON lien");
    assert!(!json.contains("layout_loo"));
    assert!(!json.contains("chain_loo"));
    let relu: Lien = serde_json::from_str(&json).expect("ancien JSON lien");
    assert!(relu.layout_loo.is_none() && relu.chain_loo.is_none());

    let original = loo::parse(&fixture()).expect("parse fixture collage").document;
    let mut selection = Selection::default();
    selection.tout_selectionner(&original);
    let extrait = original.extraire(&selection);
    let mut cible = Document::neuf();
    cible.coller(&extrait, 0.0, 0.0).expect("collage lower CTF");
    assert!(!cible.liens.is_empty());
    assert!(cible.liens.iter().all(|l| l.layout_loo.is_none() && l.chain_loo.is_none()));
}

#[test]
fn nouveau_lien_evite_les_collisions_d_etiquettes() {
    let mut doc = loo::parse(&fixture()).expect("parse collision").document;
    let entite = doc.entites[0].id;
    let association = doc.associations[0].id;
    doc.ajouter_lien(entite, association);

    let (octets, avertissements) = crate::infra::loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse collision");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    let mut numeros = Vec::new();
    for lien in &relu.document.liens {
        let layout = lien.layout_loo.as_ref().unwrap();
        let RegularLinkLabelLoo::Texte(texte) = &layout.etiquette else {
            panic!("étiquette automatique inattendue");
        };
        numeros.push(texte.strip_prefix("Lien ").unwrap().parse::<usize>().unwrap());
    }
    assert_eq!(numeros.len(), 30);
    let uniques: BTreeSet<usize> = numeros.iter().copied().collect();
    assert_eq!(uniques.len(), numeros.len(), "étiquettes dupliquées : {numeros:?}");
    let attendues: BTreeSet<usize> = (1..=32)
        .filter(|n| !matches!(n, 3 | 4 | 5))
        .chain(std::iter::once(33))
        .collect();
    assert_eq!(uniques, attendues);
}
