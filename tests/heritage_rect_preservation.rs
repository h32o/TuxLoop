//! Oracles directs des RECT CDrawHeritage sur les entrées originales v51.
//! Les saves original no-edit normalisent parfois quelques pixels : ces tests
//! vérifient la préservation de l'entrée, pas une prétendue règle metric.

use tuxloop::domain::model::{
    Alignement, Cible, Document, Formalisme, Heritage, HeritageRectsLoo, Selection,
};
use tuxloop::infra::{loo, loo_write};

fn document(relatif: &str) -> Document {
    let chemin = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(relatif);
    let octets = std::fs::read(chemin).expect("lecture fixture originale");
    loo::parse(&octets).expect("parse fixture originale").document
}

fn heritage(doc: &Document) -> &Heritage {
    assert_eq!(doc.heritages.len(), 1);
    &doc.heritages[0]
}

fn rects(h: &Heritage) -> HeritageRectsLoo {
    h.rect_loo.as_ref().expect("métadonnée rect absente")
        .rectangles_frais(h).expect("géométrie non fraîche")
}

fn dates(h: &Heritage) -> [u8; 24] {
    h.slot1_loo.as_ref().expect("métadonnée slot 1 absente").dates
}

fn verifie_aller_retour(relatif: &str, rect: [i32; 4], rect2: [i32; 4]) {
    let doc = document(relatif);
    let initial = rects(heritage(&doc));
    assert_eq!(initial.rect, rect, "{relatif}");
    assert_eq!(initial.rect2, rect2, "{relatif}");
    assert_eq!(initial.delta, [0, 0], "{relatif}");

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{relatif}: {avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse sortie Tuxloop");
    assert!(relu.avertissements.is_empty(), "{relatif}: {:?}", relu.avertissements);
    let relu_rects = rects(heritage(&relu.document));
    assert_eq!(relu_rects.rect, rect, "{relatif}");
    assert_eq!(relu_rects.rect2, rect2, "{relatif}");

    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{relatif}: {avertissements:?}");
    assert_eq!(octets, second, "{relatif}: seconde passe non idempotente");
}

#[test]
fn looping1_preserve_rect_source_et_seconde_passe() {
    verifie_aller_retour(
        "loo samples/Looping1.loo",
        [479, 540, 539, 570],
        [472, 538, 546, 572],
    );
}

#[test]
fn mcd_ctf_preserve_rect_source_et_seconde_passe() {
    verifie_aller_retour(
        "loo samples/MCD_CTF_original.loo",
        [1610, 470, 1670, 500],
        [1603, 467, 1677, 503],
    );
}

#[test]
fn p9_preserve_rect_source_et_seconde_passe() {
    verifie_aller_retour(
        "loo samples/p9_titre.loo",
        [479, 540, 540, 570],
        [471, 538, 547, 572],
    );
}

#[test]
fn escartefigue_preserve_rect_source_et_seconde_passe() {
    verifie_aller_retour(
        "loo samples/Escartefigue_MCD1_DB2_ZOS.loo",
        [1160, 980, 1220, 1010],
        [1157, 977, 1223, 1013],
    );
}

#[test]
fn déplacement_translate_les_deux_rects_sans_perdre_les_dates() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let id = heritage(&doc).id;
    let dates_avant = dates(heritage(&doc));
    assert!(doc.deplacer_cible(Cible::Heritage(id), 10.0, 20.0, Formalisme::Mcd));

    let déplaces = rects(heritage(&doc));
    assert_eq!(déplaces.delta, [10, 20]);
    assert_eq!(déplaces.rect, [1620, 490, 1680, 520]);
    assert_eq!(déplaces.rect2, [1613, 487, 1687, 523]);
    assert_eq!(dates(heritage(&doc)), dates_avant);

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    let relu = loo::parse(&octets).expect("re-parse héritage déplacé");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_eq!(rects(heritage(&relu.document)).rect, déplaces.rect);
    assert_eq!(rects(heritage(&relu.document)).rect2, déplaces.rect2);
    assert_eq!(dates(heritage(&relu.document)), dates_avant);

    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(avertissements.is_empty(), "{avertissements:?}");
    assert_eq!(octets, second);
}

#[test]
fn fractions_sont_accumulees_et_conservees_dans_json() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let id = heritage(&doc).id;
    assert!(doc.deplacer_cible(Cible::Heritage(id), 0.6, -0.6, Formalisme::Mcd));
    assert!(doc.deplacer_cible(Cible::Heritage(id), 0.6, -0.6, Formalisme::Mcd));
    assert_eq!(rects(heritage(&doc)).delta, [1, -1]);

    let json = serde_json::to_string(&doc).expect("JSON avec translation");
    let mut relu: Document = serde_json::from_str(&json).expect("rellecture JSON");
    let exactes = heritage(&relu).rect_loo.as_ref().unwrap().translation_exacte();
    assert!((exactes[0] - 1.2).abs() < 0.000_001);
    assert!((exactes[1] + 1.2).abs() < 0.000_001);
    assert!(relu.deplacer_cible(Cible::Heritage(id), 0.8, -0.8, Formalisme::Mcd));
    assert_eq!(rects(heritage(&relu)).delta, [2, -2]);

    let avant = heritage(&relu).rect_loo.clone();
    assert!(!relu.deplacer_cible(Cible::Heritage(id), f32::NAN, 0.0, Formalisme::Mcd));
    assert!(!relu.deplacer_cible(Cible::Heritage(id), f32::INFINITY, 0.0, Formalisme::Mcd));
    assert_eq!(heritage(&relu).rect_loo, avant);
}

#[test]
fn version_et_non_translation_reproduisent_le_generique() {
    for second_rect in [false, true] {
        let mut doc = document("loo samples/MCD_CTF_original.loo");
        {
            let brut = doc.heritages[0].rect_loo.as_mut().unwrap();
            brut.version = 50;
            if second_rect {
                brut.rect2[2] += 1;
            } else {
                brut.rect[2] += 1;
            }
        }
        let (octets, avertissements) = loo_write::serialize(&doc);
        assert!(avertissements.iter().any(|w| w.contains("géométrie originale")),
            "{avertissements:?}");

        let mut generique = doc.clone();
        generique.heritages[0].rect_loo = None;
        let (attendu, avertissements) = loo_write::serialize(&generique);
        assert!(avertissements.is_empty(), "{avertissements:?}");
        assert_eq!(octets, attendu, "repli différent pour second_rect={second_rect}");
    }
}

#[test]
fn edition_restauration_et_ancien_json_restent_sur_le_repli() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let position = heritage(&doc).position;
    doc.heritages[0].position += 1;
    doc.heritages[0].invalider_semantique_loo();
    doc.heritages[0].position = position;
    assert!(heritage(&doc).slot1_loo.is_none());
    assert!(heritage(&doc).rect_loo.is_none());
    let (_, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");

    let doc = document("loo samples/MCD_CTF_original.loo");
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    valeur["heritages"][0].as_object_mut().unwrap().remove("rect_loo");
    let ancien: Document = serde_json::from_value(valeur).expect("ancien JSON");
    assert!(heritage(&ancien).rect_loo.is_none());

    let mut generique = doc.clone();
    generique.heritages[0].rect_loo = None;
    assert_eq!(loo_write::serialize(&ancien).0, loo_write::serialize(&generique).0);
}

#[test]
fn collage_et_chaîne_absolue_sont_refuses_sans_toucher_la_source() {
    let source = document("loo samples/MCD_CTF_original.loo");
    let mut selection = Selection::default();
    selection.heritages.insert(heritage(&source).id);
    let extrait = source.extraire(&selection);
    let mut cible = Document::neuf();
    cible.coller(&extrait, 10.0, 20.0).expect("collage héritage");
    assert!(heritage(&cible).rect_loo.is_none());
    assert!(heritage(&source).rect_loo.is_some());

    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let id = heritage(&doc).id;
    {
        let h = &mut doc.heritages[0];
        let chain = h.liens_enfants.iter_mut()
            .find_map(|p| p.chain_loo.as_mut())
            .expect("chaîne brute MCD_CTF");
        let arc = chain.records.iter_mut()
            .find(|r| r.classe == "CDrawArcHeritage")
            .expect("arc brut");
        arc.arc_point = Some([0, 0]);
        arc.arc_extra = Some([0; 14]);
    }
    assert!(!doc.deplacer_cible(Cible::Heritage(id), 1.0, 1.0, Formalisme::Mcd));
    assert_eq!(rects(heritage(&doc)).delta, [0, 0]);
}

#[test]
fn déplacement_parent_invalide_seulement_la_géométrie() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let parent = heritage(&doc).parent_id;
    let dates_avant = dates(heritage(&doc));
    assert!(doc.deplacer_cible(Cible::Entite(parent), 5.0, 5.0, Formalisme::Mcd));
    assert!(heritage(&doc).rect_loo.is_none());
    assert_eq!(dates(heritage(&doc)), dates_avant);
    let (_, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.is_empty(), "{avertissements:?}");
}

#[test]
fn uml_ne_deplace_ni_naligne_pas_le_proprietaire_brut() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let id = heritage(&doc).id;
    let parent = heritage(&doc).parent_id;
    let avant = heritage(&doc).rect_loo.clone();

    assert!(!doc.deplacer_cible(Cible::Heritage(id), 10.0, 20.0, Formalisme::Uml));
    assert_eq!(heritage(&doc).rect_loo, avant);
    assert!(doc.boite_cible(Cible::Heritage(id), false, false, Formalisme::Mcd).is_some());
    assert!(doc.boite_cible(Cible::Heritage(id), false, false, Formalisme::Uml).is_none());

    let mut selection = Selection::default();
    selection.heritages.insert(id);
    selection.entites.insert(parent);
    let x_parent = doc.entite(parent).unwrap().x;
    assert!(!doc.aligner(
        &selection,
        Alignement::Gauche,
        false,
        false,
        Formalisme::Uml,
    ));
    assert_eq!(doc.entite(parent).unwrap().x, x_parent);
    assert_eq!(heritage(&doc).rect_loo, avant);

    assert!(doc.deplacer_cible(Cible::Heritage(id), 10.0, 20.0, Formalisme::Mld));
    assert_eq!(rects(heritage(&doc)).delta, [10, 20]);
}

#[test]
fn residu_fractionnaire_avertit_et_reparse_a_zero() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let id = heritage(&doc).id;
    assert!(doc.deplacer_cible(Cible::Heritage(id), 0.6, -0.6, Formalisme::Mcd));
    let (octets, avertissements) = loo_write::serialize(&doc);
    assert!(avertissements.iter().any(|w| w.contains("fractionnaire")), "{avertissements:?}");
    assert!(!avertissements.iter().any(|w| w.contains("géométrie originale")), "{avertissements:?}");

    let relu = loo::parse(&octets).expect("re-parse translation fractionnaire");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_eq!(heritage(&relu.document).rect_loo.as_ref().unwrap().translation_exacte(), [0.0, 0.0]);
    let (second, avertissements) = loo_write::serialize(&relu.document);
    assert!(!avertissements.iter().any(|w| w.contains("fractionnaire")), "{avertissements:?}");
    assert_eq!(octets, second);
}

fn verifie_rect_stale_reproduit_le_generique(doc: &Document) {
    let (octets, avertissements) = loo_write::serialize(doc);
    assert!(avertissements.iter().any(|w| w.contains("géométrie originale")), "{avertissements:?}");
    let mut generique = doc.clone();
    generique.heritages[0].rect_loo = None;
    let (attendu, _) = loo_write::serialize(&generique);
    assert_eq!(octets, attendu);
}

#[test]
fn edition_json_dun_participant_invalide_le_rect() {
    let doc = document("loo samples/MCD_CTF_original.loo");
    let parent = heritage(&doc).parent_id;
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    let index = valeur["entites"].as_array().unwrap().iter()
        .position(|e| e["id"].as_u64() == Some(parent as u64))
        .expect("parent JSON");
    let x = valeur["entites"][index]["x"].as_f64().unwrap();
    valeur["entites"][index]["x"] = serde_json::json!(x + 7.0);
    let mut modifie: Document = serde_json::from_value(valeur).expect("JSON parent modifié");
    let id = heritage(&modifie).id;
    let avant = heritage(&modifie).rect_loo.clone();
    assert!(!modifie.deplacer_cible(Cible::Heritage(id), 3.0, 4.0, Formalisme::Mcd));
    assert_eq!(heritage(&modifie).rect_loo, avant);
    verifie_rect_stale_reproduit_le_generique(&modifie);
}

#[test]
fn suppression_json_dune_rubrique_invalide_le_rect() {
    let doc = document("loo samples/MCD_CTF_original.loo");
    let h = heritage(&doc);
    let participant = std::iter::once(h.parent_id)
        .chain(h.enfants.iter().copied())
        .find(|&id| doc.entite(id).is_some_and(|e| !e.rubriques.is_empty()))
        .expect("participant avec rubrique");
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    let index = valeur["entites"].as_array().unwrap().iter()
        .position(|e| e["id"].as_u64() == Some(participant as u64))
        .expect("participant JSON");
    let rubriques = valeur["entites"][index]["rubriques"].as_array_mut().unwrap();
    assert!(!rubriques.is_empty());
    rubriques.pop();
    let modifie: Document = serde_json::from_value(valeur).expect("JSON rubriques modifiées");
    verifie_rect_stale_reproduit_le_generique(&modifie);
}

#[test]
fn ancien_json_sans_empreinte_des_participants_echoue_en_repli() {
    let doc = document("loo samples/MCD_CTF_original.loo");
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    valeur["heritages"][0]["rect_loo"].as_object_mut().unwrap().remove("participants");
    let ancien: Document = serde_json::from_value(valeur).expect("JSON première implémentation");
    assert!(heritage(&ancien).rect_loo.as_ref().unwrap().participants.is_empty());
    verifie_rect_stale_reproduit_le_generique(&ancien);
}

#[test]
fn translation_et_chaines_absolues_ne_rejouent_aucun_record_brut() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let id = heritage(&doc).id;
    assert!(doc.deplacer_cible(Cible::Heritage(id), 3.0, 4.0, Formalisme::Mcd));
    let nombre_chaines = heritage(&doc).liens_enfants.iter()
        .filter(|p| p.chain_loo.is_some())
        .count();
    assert!(nombre_chaines > 0);
    for props in &mut doc.heritages[0].liens_enfants {
        let Some(chain) = props.chain_loo.as_mut() else { continue };
        for rec in &mut chain.records {
            if rec.classe == "CDrawArcHeritage" {
                rec.arc_point = Some([0, 0]);
                rec.arc_extra = Some([0; 14]);
            }
        }
    }

    let (octets, avertissements) = loo_write::serialize(&doc);
    assert_eq!(
        avertissements.iter().filter(|w| w.contains("chaîne du participant")).count(),
        nombre_chaines,
        "{avertissements:?}"
    );
    assert!(avertissements.iter().any(|w| w.contains("géométrie originale")), "{avertissements:?}");

    let mut generique = doc.clone();
    generique.heritages[0].rect_loo = None;
    for props in &mut generique.heritages[0].liens_enfants {
        props.chain_loo = None;
    }
    let (attendu, _) = loo_write::serialize(&generique);
    assert_eq!(octets, attendu, "une chaîne absolue a été rejouée avec le propriétaire translaté");
}

#[test]
fn collage_non_nul_ne_rejoue_pas_les_chaines_semantiques_absolues() {
    let mut source = document("loo samples/MCD_CTF_original.loo");
    let nombre_chaines = heritage(&source).liens_enfants.iter()
        .filter(|p| p.chain_loo.is_some())
        .count();
    assert!(nombre_chaines > 0);
    for props in &mut source.heritages[0].liens_enfants {
        let Some(chain) = props.chain_loo.as_mut() else { continue };
        for rec in &mut chain.records {
            if rec.classe == "CDrawArcHeritage" {
                rec.arc_point = Some([0, 0]);
                rec.arc_extra = Some([0; 14]);
            }
        }
    }
    let mut selection = Selection::default();
    selection.heritages.insert(heritage(&source).id);
    let extrait = source.extraire(&selection);
    let mut cible = Document::neuf();
    cible.coller(&extrait, 10.0, 20.0).expect("collage non nul");
    assert_eq!(cible.heritages.len(), 1);
    assert!(cible.heritages[0].geometrie_loo_invalidee);
    assert!(cible.heritages[0].liens_enfants.iter()
        .filter_map(|p| p.chain_loo.as_ref())
        .all(|chain| chain.geometrie_invalidee));

    let (octets, avertissements) = loo_write::serialize(&cible);
    assert_eq!(
        avertissements.iter().filter(|w| w.contains("chaîne du participant")).count(),
        nombre_chaines,
        "{avertissements:?}"
    );
    let mut generique = cible.clone();
    for props in &mut generique.heritages[0].liens_enfants {
        props.chain_loo = None;
    }
    let (attendu, _) = loo_write::serialize(&generique);
    assert_eq!(octets, attendu, "une chaîne absolue a survécu au collage non nul");
}

#[test]
fn marqueur_explicite_invalide_meme_un_rect_present() {
    let mut doc = document("loo samples/MCD_CTF_original.loo");
    let id = heritage(&doc).id;
    doc.heritages[0].geometrie_loo_invalidee = true;
    assert!(heritage(&doc).rect_loo.is_some());
    assert!(!doc.deplacer_cible(Cible::Heritage(id), 1.0, 1.0, Formalisme::Mcd));
    verifie_rect_stale_reproduit_le_generique(&doc);
}
