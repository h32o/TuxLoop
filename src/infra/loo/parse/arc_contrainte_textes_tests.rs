//! Tests de la réparation au chargement des références de textes manquantes
//! des arcs CDrawArcContrainte (défauts original : « ??? » en slot 0, chaîne
//! vide en slots 1 et 2, chaque slot indépendamment).
//!
//! Les tests unitaires construisent des records synthétiques ; les tests de
//! bout en bout sérialisent un document synthétique, corrompent un slot du
//! bloc de liaison en phase 2 puis vérifient parse → capture → écriture →
//! re-parse. Aucun fichier réel n'est utilisé.

use std::collections::HashMap;
use super::arc_contrainte_textes::reparer_textes_manquants_arcs_contrainte;
use super::collection::{parse_collection, Collection};
use super::entete::parse_entete;
use super::ids::build_par_id;
use super::script::parse_script;
use super::super::reader::{parse_corps, Reader, Record};
use crate::domain::model::{
    rayon_type_contrainte, ContrainteArcRecordLoo, ContrainteArcsLoo, Document, Entite,
    Illustration, Rubrique, SgbD, TypeRubrique,
};
use crate::infra::loo::parse as parse_loo;
use crate::infra::loo_write::corps_texte_slot;
use crate::infra::loo_write::serialize as serialize_loo;

// ---------- constructeurs synthétiques ----------

fn arc_contrainte(id: i32, version: i32, block: [i32; 6]) -> Record {
    let mut r = Record::new("CDrawArcContrainte".to_string(), id);
    r.version = version;
    r.is_arc = true;
    r.block = block;
    r.corps_brut = vec![0u8; 186];
    r
}

fn texte_slot(id: i32, csl1: &[&str], u4dc: u16, parent: i32) -> Record {
    let possede: Vec<String> = csl1.iter().map(|s| s.to_string()).collect();
    let mut r = Record::new("CDrawTexte".to_string(), id);
    r.version = 51;
    r.corps_brut = corps_texte_slot(id, &possede, u4dc);
    r.block = [0, 0, 0, 0, 0, parent];
    r.csl1 = possede;
    r.u4dc = u4dc;
    r
}

fn decoder_texte(corps: &[u8]) -> Record {
    let mut r = Reader::new(corps);
    let mut warn = Vec::new();
    parse_corps(&mut r, "CDrawTexte", &mut warn).expect("corps CDrawTexte décodable")
}

fn reparer(records: &mut Vec<Record>, blocks_ok: bool) -> Vec<String> {
    let mut warn = Vec::new();
    reparer_textes_manquants_arcs_contrainte(records, blocks_ok, &mut warn);
    warn
}

// ---------- tests unitaires ----------

#[test]
fn slot_nul_zero_repare_en_point_interrogation() {
    let mut records = vec![
        arc_contrainte(1, 51, [0, 11, 12, 0, 2, 100]),
        texte_slot(11, &[""], 1, 1),
        texte_slot(12, &[""], 2, 1),
        arc_contrainte(2, 51, [21, 22, 23, 1, 0, 200]),
        texte_slot(21, &[""], 0, 2),
        texte_slot(22, &[""], 1, 2),
        texte_slot(23, &[""], 2, 2),
    ];
    let warn = reparer(&mut records, true);
    assert_eq!(records.len(), 8, "un seul texte synthétisé");
    assert_eq!(warn.len(), 1, "{warn:?}");
    assert!(warn[0].contains("slot 0"), "{warn:?}");
    // L'arc 1 slot 0 pointe vers le texte neuf ; les autres slots sont intacts.
    assert_eq!(records[0].block[1..], [11, 12, 0, 2, 100]);
    let tid = records[0].block[0];
    assert!(tid > 23, "id neuf au-dessus du max existant (23)");
    let texte = records.iter().find(|r| r.id == tid).expect("texte synthétisé");
    assert_eq!(texte.classe, "CDrawTexte");
    assert_eq!(texte.version, 51);
    assert_eq!(texte.block, [0, 0, 0, 0, 0, 1]);
    assert_eq!(texte.csl1, vec!["???".to_string()]);
    assert_eq!(texte.u4dc, 0);
    assert!(texte.elements.is_empty());
    let decode = decoder_texte(&texte.corps_brut);
    assert_eq!(decode.csl1, vec!["???".to_string()]);
    assert_eq!(decode.u4dc, 0);
    assert!(decode.elements.is_empty());
    // L'arc 2, complet, n'est pas touché.
    assert_eq!(records[3].block, [21, 22, 23, 1, 0, 200]);
}

#[test]
fn reference_non_resolue_reparee() {
    let mut records = vec![
        arc_contrainte(1, 51, [999, 11, 12, 0, 0, 100]),
        texte_slot(11, &[""], 1, 1),
        texte_slot(12, &[""], 2, 1),
    ];
    let warn = reparer(&mut records, true);
    assert_eq!(records.len(), 4);
    assert_eq!(warn.len(), 1, "{warn:?}");
    let tid = records[0].block[0];
    assert_ne!(tid, 999);
    assert_ne!(tid, 0);
    let texte = records.iter().find(|r| r.id == tid).expect("texte synthétisé");
    assert_eq!(texte.csl1, vec!["???".to_string()]);
}

#[test]
fn texte_vide_resolu_preserve_octet_pour_octet() {
    let mut records = vec![
        arc_contrainte(1, 51, [11, 12, 13, 0, 0, 100]),
        texte_slot(11, &[""], 0, 1), // texte vide existant : ne doit pas devenir « ??? »
        texte_slot(12, &[""], 1, 1),
        texte_slot(13, &[""], 2, 1),
    ];
    let corps_avant: Vec<Vec<u8>> = records.iter().map(|r| r.corps_brut.clone()).collect();
    let blocs_avant: Vec<[i32; 6]> = records.iter().map(|r| r.block).collect();
    let warn = reparer(&mut records, true);
    assert!(warn.is_empty(), "{warn:?}");
    assert_eq!(records.len(), 4, "aucun texte synthétisé");
    for (i, r) in records.iter().enumerate() {
        assert_eq!(r.corps_brut, corps_avant[i], "corps {i} modifié");
        assert_eq!(r.block, blocs_avant[i], "bloc {i} modifié");
    }
}

#[test]
fn slots_repares_independamment() {
    let mut records = vec![
        arc_contrainte(1, 51, [0, 0, 13, 0, 0, 100]),
        texte_slot(13, &[""], 2, 1),
    ];
    let warn = reparer(&mut records, true);
    assert_eq!(records.len(), 4, "deux textes synthétisés");
    assert_eq!(warn.len(), 2, "{warn:?}");
    assert_eq!(records[0].block[2], 13, "slot 2 résolu préservé");
    let t0 = records.iter().find(|r| r.id == records[0].block[0]).expect("slot 0");
    let t1 = records.iter().find(|r| r.id == records[0].block[1]).expect("slot 1");
    assert_eq!(t0.csl1, vec!["???".to_string()]);
    assert_eq!(t0.u4dc, 0);
    assert_eq!(t1.csl1, vec![String::new()]);
    assert_eq!(t1.u4dc, 1);
    assert_ne!(t0.id, t1.id);
}

#[test]
fn aucun_role_tete_queue_ni_regeneration_a_c() {
    // Tête (block[3]=0) et queue (block[4]=0) perdent toutes deux leur slot 0 :
    // les deux reçoivent « ??? », sans distinction de rôle ni étiquette A_C.
    let mut records = vec![
        arc_contrainte(1, 51, [0, 11, 12, 0, 2, 100]),
        arc_contrainte(2, 51, [0, 21, 22, 1, 0, 200]),
        texte_slot(11, &[""], 1, 1),
        texte_slot(12, &[""], 2, 1),
        texte_slot(21, &[""], 1, 2),
        texte_slot(22, &[""], 2, 2),
    ];
    let warn = reparer(&mut records, true);
    assert_eq!(warn.len(), 2, "{warn:?}");
    assert_eq!(records.len(), 8);
    for arc in [&records[0], &records[1]] {
        let texte = records.iter().find(|r| r.id == arc.block[0]).expect("texte slot 0");
        assert_eq!(texte.csl1, vec!["???".to_string()], "arc {}", arc.id);
    }
    for r in &records {
        assert!(!r.csl1.iter().any(|s| s.starts_with("A_C")),
            "étiquette A_C interdite sur le record {}", r.id);
    }
}

#[test]
fn mauvaise_classe_non_reparee_echec_ferme() {
    let mut autres = Record::new("CDrawContrainte".to_string(), 50);
    autres.version = 51;
    let mut records = vec![
        arc_contrainte(1, 51, [50, 11, 12, 0, 0, 100]),
        autres,
        texte_slot(11, &[""], 1, 1),
        texte_slot(12, &[""], 2, 1),
    ];
    let warn = reparer(&mut records, true);
    assert!(warn.is_empty(), "{warn:?}");
    assert_eq!(records.len(), 4, "aucune réparation sur mauvaise classe");
    assert_eq!(records[0].block[0], 50, "référence invalide laissée telle quelle");
}

#[test]
fn version_anterieure_et_autres_familles_non_reparees() {
    let mut v26 = arc_contrainte(1, 26, [0, 0, 0, 0, 0, 100]);
    v26.corps_brut = vec![0u8; 120];
    let mut heritage = Record::new("CDrawArcHeritage".to_string(), 2);
    heritage.version = 51;
    heritage.is_arc = true;
    heritage.block = [0, 0, 0, 0, 0, 100];
    heritage.corps_brut = vec![0u8; 186];
    let mut arc = Record::new("CDrawArc".to_string(), 3);
    arc.version = 51;
    arc.is_arc = true;
    arc.block = [0, 0, 0, 0, 0, 100];
    arc.corps_brut = vec![0u8; 186];
    let mut records = vec![v26, heritage, arc];
    let warn = reparer(&mut records, true);
    assert!(warn.is_empty(), "{warn:?}");
    assert_eq!(records.len(), 3);
    assert_eq!(records[0].block, [0, 0, 0, 0, 0, 100]);
    assert_eq!(records[1].block, [0, 0, 0, 0, 0, 100]);
    assert_eq!(records[2].block, [0, 0, 0, 0, 0, 100]);
}

#[test]
fn ids_neufs_uniques_et_indexables() {
    let mut records = vec![
        arc_contrainte(5, 51, [0, 0, 0, 0, 7, 100]),
        arc_contrainte(7, 51, [0, 0, 0, 5, 0, 200]),
    ];
    let warn = reparer(&mut records, true);
    assert_eq!(warn.len(), 6, "{warn:?}");
    assert_eq!(records.len(), 8);
    let par_id = build_par_id(&records);
    let mut ids_neufs = Vec::new();
    for arc in [&records[0], &records[1]] {
        for slot in 0..3 {
            let tid = arc.block[slot];
            assert!(tid > 7, "id neuf {tid} au-dessus du max 7");
            assert!(par_id.contains_key(&tid), "id {tid} indexable");
            ids_neufs.push(tid);
        }
    }
    ids_neufs.sort();
    ids_neufs.dedup();
    assert_eq!(ids_neufs.len(), 6, "ids neufs tous distincts");
}

#[test]
fn id_neuf_ne_resout_pas_une_reference_pendante_etrangere() {
    // Le prochain id après le max des records (100) est 101, mais 101 est
    // déjà référencé par le slot 0 d'une autre contrainte, sans record correspondant.
    let mut contrainte = Record::new("CDrawContrainte".to_string(), 100);
    contrainte.version = 51;
    contrainte.block = [101, 0, 0, 0, 0, 0];
    let mut records = vec![
        arc_contrainte(1, 51, [0, 11, 12, 0, 0, 100]),
        texte_slot(11, &[""], 1, 1),
        texte_slot(12, &[""], 2, 1),
        contrainte,
    ];
    let warn = reparer(&mut records, true);
    assert_eq!(warn.len(), 1, "{warn:?}");
    assert_eq!(records.len(), 5);
    let tid = records[0].block[0];
    assert_eq!(tid, 102, "101 doit rester réservé à la référence pendante");
    assert_eq!(records[3].block[0], 101, "référence étrangère inchangée");
    let par_id = build_par_id(&records);
    assert!(!par_id.contains_key(&101), "la référence pendante ne doit pas être résolue");
    let index = par_id[&tid];
    assert_eq!(records[index].classe, "CDrawTexte");
    assert_eq!(records[index].block, [0, 0, 0, 0, 0, 1]);
}

#[test]
fn blocs_invalides_aucune_reparation() {
    let mut records = vec![arc_contrainte(1, 51, [0, 0, 0, 0, 0, 100])];
    let warn = reparer(&mut records, false);
    assert!(warn.is_empty(), "{warn:?}");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].block, [0, 0, 0, 0, 0, 100]);
}

#[test]
fn corps_synthetise_sans_element_ni_compteur() {
    // Slot 1 manquant : texte vide sans élément (pas de synthèse de marqueur).
    let mut records = vec![
        arc_contrainte(1, 51, [11, 0, 12, 0, 0, 100]),
        texte_slot(11, &[""], 0, 1),
        texte_slot(12, &[""], 2, 1),
    ];
    reparer(&mut records, true);
    assert_eq!(records.len(), 4);
    let tid = records[0].block[1];
    let texte = records.iter().find(|r| r.id == tid).expect("texte synthétisé");
    let decode = decoder_texte(&texte.corps_brut);
    assert_eq!(decode.csl1, vec![String::new()]);
    assert_eq!(decode.u4dc, 1);
    assert!(decode.elements.is_empty(), "aucun élément synthétisé");
    // n_elements = 0 : les 4 derniers octets du corps sont nuls.
    let n = texte.corps_brut.len();
    assert_eq!(&texte.corps_brut[n - 4..], &0i32.to_le_bytes());
    assert_eq!(texte.corps_brut.len(), 596, "forme du texte vide original");
}

// ---------- bout en bout : sérialisation, corruption, re-parse ----------

fn document_avec_contrainte() -> Document {
    let mut doc = Document::neuf();
    // SGBD concret : le « Générique » synthétique avertit à chaque persistance.
    doc.sgbd = SgbD::Access;
    let id_e = doc.next_id();
    doc.entites.push(Entite {
        id: id_e,
        nom: "ENTITE".into(),
        commentaire: String::new(),
        x: 100.0,
        y: 100.0,
        largeur: 150.0,
        hauteur_stockee: None,
        uml_loo: None,
        slot2_csl1_loo: None,
        textes_loo: None,
        rubriques: vec![Rubrique::nouveau(1, "ID", TypeRubrique::Entier, true)],
    });
    let id_c = doc.next_id();
    doc.illustrations.push(Illustration::Contrainte {
        id: id_c,
        x: 400.0,
        y: 100.0,
        rayon: rayon_type_contrainte(0),
        type_contrainte: 0,
        nom: "Contrainte 1".into(),
        commentaire: String::new(),
        script_sql: String::new(),
        textes_loo: None,
        arcs_loo: None,
        rect_loo: None,
        liens: vec![id_e],
    });
    doc
}

/// Walk interne de la phase 1 pour repérer le début des blocs de liaison
/// (phase 2) et les records dans l'ordre de la collection.
fn reperer_phase2(data: &[u8]) -> (usize, Vec<Record>) {
    let mut r = Reader::new(data);
    let mut warn: Vec<String> = Vec::new();
    let entete = parse_entete(&mut r, &mut warn).expect("en-tête");
    parse_script(&mut r, &mut warn);
    let Collection { records, walk_ok } =
        parse_collection(&mut r, entete.version, &mut warn).expect("collection");
    assert!(walk_ok, "walk incomplet : {warn:?}");
    (r.pos, records)
}

fn taille_bloc_phase2(rec: &Record) -> usize {
    24 + if rec.is_arc || rec.classe == "CDrawTrait" || rec.classe == "CDrawFleche" {
        14
    } else {
        0
    }
}

fn offset_bloc(phase2: usize, records: &[Record], index: usize) -> usize {
    phase2 + records[..index].iter().map(taille_bloc_phase2).sum::<usize>()
}

fn corrompre_slot(data: &[u8], offset: usize, slot: usize, valeur: i32) -> Vec<u8> {
    let mut d = data.to_vec();
    let off = offset + 4 * slot;
    d[off..off + 4].copy_from_slice(&valeur.to_le_bytes());
    d
}

fn arcs_contrainte<'a>(doc: &'a Document, nom: &str) -> &'a ContrainteArcsLoo {
    doc.illustrations.iter().find_map(|ill| match ill {
        Illustration::Contrainte { nom: n, arcs_loo: Some(arcs), .. } if n == nom => Some(arcs),
        _ => None,
    }).unwrap_or_else(|| panic!("arcs bruts de {nom} absents"))
}

/// Vérifie qu'un slot 0 corrompu (nul ou non résolu) est réparé en « ??? »,
/// que la paire reste capturée, que les sept autres records sont préservés
/// octet pour octet et que le round-trip écriture/re-parse est stable.
fn verifier_reparation_slot0(data_saine: &[u8], data_corrompue: &[u8], index_arc: usize) {
    let (_phase2, records) = reperer_phase2(data_saine);
    let id_arc = records[index_arc].id;
    let max_id = records.iter().map(|r| r.id).max().unwrap();

    // Contrôle : le fichier sain capture la paire, sans repli sémantique.
    let sain = parse_loo(data_saine).expect("parse sain");
    assert!(
        !sain.avertissements.iter().any(|w| w.contains("régénération sémantique")),
        "{:?}", sain.avertissements);
    let chain_saine = &arcs_contrainte(&sain.document, "Contrainte 1").liens[0];
    assert_eq!(chain_saine.records.len(), 8);
    // Contrôle : le slot 0 sain n'est pas déjà « ??? » (repli sémantique vide).
    let arc_sain = chain_saine.records.iter()
        .find(|r| r.classe == "CDrawArcContrainte" && r.id == id_arc).expect("arc sain");
    let texte_sain = chain_saine.records.iter()
        .find(|r| r.id == arc_sain.block[0]).expect("texte slot 0 sain");
    assert_eq!(decoder_texte(&texte_sain.corps).csl1, vec![String::new()]);

    // Fichier corrompu : réparation puis capture de la paire complète.
    let repare = parse_loo(data_corrompue).expect("parse corrompu");
    assert!(repare.avertissements.iter().any(|w| w.contains("slot 0")), "{:?}", repare.avertissements);
    assert!(
        !repare.avertissements.iter().any(|w| w.contains("régénération sémantique")),
        "{:?}", repare.avertissements);
    let arcs = arcs_contrainte(&repare.document, "Contrainte 1");
    assert_eq!(arcs.liens.len(), 1);
    let chain = &arcs.liens[0];
    assert_eq!(chain.records.len(), 8);

    // L'arc corrompu pointe vers un texte « ??? » neuf, au-dessus du max.
    let arc = chain.records.iter()
        .find(|r| r.classe == "CDrawArcContrainte" && r.id == id_arc).expect("arc corrompu");
    let tid = arc.block[0];
    assert!(tid > max_id, "id neuf {tid} au-dessus du max {max_id}");
    let texte = chain.records.iter().find(|r| r.id == tid).expect("texte synthétisé");
    assert_eq!(texte.classe, "CDrawTexte");
    assert_eq!(texte.block, [0, 0, 0, 0, 0, id_arc]);
    let decode = decoder_texte(&texte.corps);
    assert_eq!(decode.csl1, vec!["???".to_string()]);
    assert_eq!(decode.u4dc, 0);
    assert!(decode.elements.is_empty());

    // Les sept autres records sont octet pour octet ceux du fichier sain.
    let par_id_sain: HashMap<i32, &ContrainteArcRecordLoo> =
        chain_saine.records.iter().map(|r| (r.id, r)).collect();
    for rec in &chain.records {
        if rec.id == tid { continue; }
        let ancien = par_id_sain.get(&rec.id)
            .unwrap_or_else(|| panic!("record {} absent du fichier sain", rec.id));
        assert_eq!(rec.classe, ancien.classe);
        assert_eq!(rec.corps, ancien.corps, "corps du record {}", rec.id);
        if rec.id == id_arc {
            let mut attendue = ancien.block;
            attendue[0] = tid;
            assert_eq!(rec.block, attendue);
        } else {
            assert_eq!(rec.block, ancien.block, "bloc du record {}", rec.id);
        }
    }

    // Round-trip : écriture sans avertissement, re-parse stable, idempotent.
    let (data2, warns2) = serialize_loo(&repare.document);
    assert!(warns2.is_empty(), "{warns2:?}");
    let reparse = parse_loo(&data2).expect("re-parse");
    assert!(reparse.avertissements.is_empty(), "{:?}", reparse.avertissements);
    let chain2 = &arcs_contrainte(&reparse.document, "Contrainte 1").liens[0];
    assert_eq!(chain2.records.len(), 8);
    let encore = chain2.records.iter().any(|r| {
        r.classe == "CDrawTexte" && decoder_texte(&r.corps).csl1 == vec!["???".to_string()]
    });
    assert!(encore, "texte « ??? » perdu au round-trip");
    let (data3, warns3) = serialize_loo(&reparse.document);
    assert!(warns3.is_empty(), "{warns3:?}");
    assert_eq!(data2, data3, "second aller-retour non idempotent");
}

#[test]
fn bout_en_bout_slot_zero_nul_repare_puis_round_trip() {
    let (data, warns) = serialize_loo(&document_avec_contrainte());
    assert!(warns.is_empty(), "{warns:?}");
    let (phase2, records) = reperer_phase2(&data);
    let index_arc = records.iter().position(|r| r.classe == "CDrawArcContrainte")
        .expect("arc de contrainte présent");
    let offset = offset_bloc(phase2, &records, index_arc);
    let corrompu = corrompre_slot(&data, offset, 0, 0);
    verifier_reparation_slot0(&data, &corrompu, index_arc);
}

#[test]
fn bout_en_bout_slot_zero_non_resolu_repare_puis_round_trip() {
    let (data, warns) = serialize_loo(&document_avec_contrainte());
    assert!(warns.is_empty(), "{warns:?}");
    let (phase2, records) = reperer_phase2(&data);
    let index_arc = records.iter().position(|r| r.classe == "CDrawArcContrainte")
        .expect("arc de contrainte présent");
    let offset = offset_bloc(phase2, &records, index_arc);
    let corrompu = corrompre_slot(&data, offset, 0, i32::MAX);
    verifier_reparation_slot0(&data, &corrompu, index_arc);
}

#[test]
fn bout_en_bout_slot_un_nul_repare_en_chaine_vide() {
    let (data, warns) = serialize_loo(&document_avec_contrainte());
    assert!(warns.is_empty(), "{warns:?}");
    let (phase2, records) = reperer_phase2(&data);
    let index_arc = records.iter().position(|r| r.classe == "CDrawArcContrainte")
        .expect("arc de contrainte présent");
    let id_arc = records[index_arc].id;
    let offset = offset_bloc(phase2, &records, index_arc);
    let corrompu = corrompre_slot(&data, offset, 1, 0);

    let repare = parse_loo(&corrompu).expect("parse corrompu");
    assert!(repare.avertissements.iter().any(|w| w.contains("slot 1")), "{:?}", repare.avertissements);
    assert!(
        !repare.avertissements.iter().any(|w| w.contains("régénération sémantique")),
        "{:?}", repare.avertissements);
    let chain = &arcs_contrainte(&repare.document, "Contrainte 1").liens[0];
    assert_eq!(chain.records.len(), 8);
    let arc = chain.records.iter()
        .find(|r| r.classe == "CDrawArcContrainte" && r.id == id_arc).expect("arc");
    let texte = chain.records.iter().find(|r| r.id == arc.block[1]).expect("texte slot 1");
    let decode = decoder_texte(&texte.corps);
    assert_eq!(decode.csl1, vec![String::new()]);
    assert_eq!(decode.u4dc, 1);
    assert!(decode.elements.is_empty());

    let (data2, warns2) = serialize_loo(&repare.document);
    assert!(warns2.is_empty(), "{warns2:?}");
    let reparse = parse_loo(&data2).expect("re-parse");
    assert!(reparse.avertissements.is_empty(), "{:?}", reparse.avertissements);
    assert_eq!(arcs_contrainte(&reparse.document, "Contrainte 1").liens[0].records.len(), 8);
}

#[test]
fn bout_en_bout_mauvaise_classe_reste_en_echec_ferme() {
    let (data, warns) = serialize_loo(&document_avec_contrainte());
    assert!(warns.is_empty(), "{warns:?}");
    let (phase2, records) = reperer_phase2(&data);
    let index_arc = records.iter().position(|r| r.classe == "CDrawArcContrainte")
        .expect("arc de contrainte présent");
    let id_contrainte = records.iter().find(|r| r.classe == "CDrawContrainte")
        .expect("record contrainte").id;
    let offset = offset_bloc(phase2, &records, index_arc);
    // Slot 0 pointé vers un record qui n'est pas un CDrawTexte.
    let corrompu = corrompre_slot(&data, offset, 0, id_contrainte);

    let reparse = parse_loo(&corrompu).expect("parse corrompu");
    assert!(
        !reparse.avertissements.iter().any(|w| w.contains("slot 0")),
        "aucune réparation sur mauvaise classe : {:?}", reparse.avertissements);
    assert!(
        reparse.avertissements.iter().any(|w| w.contains("régénération sémantique")),
        "repli sémantique attendu : {:?}", reparse.avertissements);
    let absent = reparse.document.illustrations.iter().any(|ill| matches!(
        ill,
        Illustration::Contrainte { nom, arcs_loo: None, .. } if nom == "Contrainte 1"
    ));
    assert!(absent, "arcs_loo doit rester absent (échec fermé)");
}
