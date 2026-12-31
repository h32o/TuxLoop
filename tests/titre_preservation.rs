//! Préservation des propriétaires CDrawTitre et de leurs trois textes.
//! Oracle : bundles originaux Escartefigue et p9_titre, ids normalisés.

use std::collections::BTreeMap;
use tuxloop::domain::model::{
    version_source_titre_supportee, Cible, Document, Formalisme, Illustration, Selection, TitreFondLoo, TitreLoo,
};
use tuxloop::infra::{loo, loo_write};

const RECT_ESC_1: [i32; 4] = [1270, 850, 1560, 928];
const RECT_ESC_2: [i32; 4] = [1860, 20, 2160, 130];
const RECT_ESC_3: [i32; 4] = [257, 200, 678, 270];
const RECT_P9_1: [i32; 4] = [470, 360, 569, 382];
const RECT_P9_2: [i32; 4] = [450, 270, 526, 292];
const RECT_LIVRE_1: [i32; 4] = [410, 340, 690, 380];
const RECT_LIVRE_STYLE: [i32; 4] = [410, 430, 745, 470];

fn document(nom: &str) -> Document {
    let octets = std::fs::read(
        format!("{}/tests/fixtures/loo samples/{nom}", env!("CARGO_MANIFEST_DIR")),
    )
    .expect("lecture échantillon titre");
    let parsed = loo::parse(&octets).expect("parse échantillon titre");
    assert!(parsed.avertissements.is_empty(), "{:?}", parsed.avertissements);
    parsed.document
}

fn document_v47(nom: &str) -> Document {
    let octets = std::fs::read(
        format!("{}/tests/fixtures/loo samples/{nom}", env!("CARGO_MANIFEST_DIR")),
    )
    .expect("lecture échantillon titre v47");
    let parsed = loo::parse(&octets).expect("parse échantillon titre v47");
    assert_eq!(parsed.avertissements.len(), 2, "{:?}", parsed.avertissements);
    assert!(parsed.avertissements.iter().any(|w| w.contains("version du format 47")));
    assert!(parsed.avertissements.iter().any(|w| w.contains("script LDD embarqué introuvable")));
    parsed.document
}

fn document_probe(nom: &str) -> Document {
    let octets = std::fs::read(format!(
        "{}/tests/fixtures/scratchpad/wine_normalization/cases/title_v47_proton_manual/{nom}",
        env!("CARGO_MANIFEST_DIR"),
    ))
    .expect("lecture sonde originale titre");
    let parsed = loo::parse(&octets).expect("parse sonde originale titre");
    assert!(parsed.avertissements.is_empty(), "{nom}: {:?}", parsed.avertissements);
    parsed.document
}

fn rect(ill: &Illustration) -> [i32; 4] {
    match ill {
        Illustration::Titre { x1, y1, x2, y2, .. } => [
            x1.min(*x2) as i32,
            y1.min(*y2) as i32,
            x1.max(*x2) as i32,
            y1.max(*y2) as i32,
        ],
        _ => panic!("illustration qui n'est pas un titre"),
    }
}

fn titre<'a>(doc: &'a Document, rect_cible: [i32; 4]) -> &'a Illustration {
    doc.illustrations.iter()
        .find(|ill| matches!(ill, Illustration::Titre { .. }) && rect(ill) == rect_cible)
        .unwrap_or_else(|| panic!("titre {rect_cible:?} absent"))
}

fn titre_mut<'a>(doc: &'a mut Document, rect_cible: [i32; 4]) -> &'a mut Illustration {
    doc.illustrations.iter_mut()
        .find(|ill| matches!(ill, Illustration::Titre { .. }) && rect(ill) == rect_cible)
        .unwrap_or_else(|| panic!("titre {rect_cible:?} absent"))
}

fn forme(ill: &Illustration) -> &TitreLoo {
    match ill {
        Illustration::Titre { titre_loo: Some(forme), .. } => forme,
        _ => panic!("forme brute de titre absente"),
    }
}

fn normalise(mut corps: Vec<u8>) -> Vec<u8> {
    corps[100..104].fill(0);
    corps
}

fn normalise_sans_rect(mut corps: Vec<u8>) -> Vec<u8> {
    corps = normalise(corps);
    corps[172..188].fill(0);
    corps
}

fn position_unique(haystack: &[u8], needle: &[u8]) -> usize {
    let mut positions = haystack.windows(needle.len()).enumerate()
        .filter(|(_, window)| *window == needle)
        .map(|(index, _)| index);
    let first = positions.next().expect("corps de titre absent du fichier");
    assert!(positions.next().is_none(), "corps de titre non unique");
    first
}

#[derive(Debug, PartialEq)]
struct Signature {
    flags: u16,
    style: [i32; 8],
    texte: String,
    fond: TitreFondLoo,
    owner: Vec<u8>,
    textes: [Vec<u8>; 3],
}

fn signature(ill: &Illustration) -> Signature {
    match ill {
        Illustration::Titre { texte, style, flags, fond, .. } => {
            let forme = forme(ill);
            Signature {
                flags: *flags,
                style: *style,
                texte: texte.clone(),
                fond: *fond,
                owner: normalise(forme.owner.corps.clone()),
                textes: forme.textes.clone().map(|t| normalise(t.corps)),
            }
        }
        _ => panic!("illustration qui n'est pas un titre"),
    }
}

fn bundles(doc: &Document) -> BTreeMap<[i32; 4], Signature> {
    let mut result = BTreeMap::new();
    for ill in &doc.illustrations {
        if matches!(ill, Illustration::Titre { .. }) {
            let cle = rect(ill);
            assert!(result.insert(cle, signature(ill)).is_none(), "rect dupliqué {cle:?}");
        }
    }
    result
}

fn effacer_forme(doc: &mut Document, rect_cible: [i32; 4]) {
    match titre_mut(doc, rect_cible) {
        Illustration::Titre { titre_loo, .. } => *titre_loo = None,
        _ => unreachable!(),
    }
}

fn verifier_seconde_passe(octets: &[u8]) -> Document {
    let relu = loo::parse(octets).expect("re-parse titre");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    let (second, warnings) = loo_write::serialize(&relu.document);
    assert!(!warnings.iter().any(|w| w.contains("forme originale non rejouée")), "{warnings:?}");
    assert_eq!(octets, second, "second aller-retour non idempotent");
    relu.document
}

fn verifier_stabilisation_v47(octets: &[u8], nom: &str) -> (Document, Document) {
    let premier = loo::parse(octets).expect("re-parse titre v47 converti");
    assert!(premier.avertissements.is_empty(), "{nom}: {:?}", premier.avertissements);
    let (second, warnings) = loo_write::serialize(&premier.document);
    assert!(!warnings.iter().any(|w| w.contains("forme originale non rejouée")),
        "{nom}: {warnings:?}");
    let second_relu = loo::parse(&second).expect("re-parse seconde génération v47");
    assert!(second_relu.avertissements.is_empty(), "{nom}: {:?}", second_relu.avertissements);
    let (third, warnings) = loo_write::serialize(&second_relu.document);
    assert!(!warnings.iter().any(|w| w.contains("forme originale non rejouée")),
        "{nom}: {warnings:?}");
    assert!(second == third, "{nom}: secondes et troisièmes générations différentes");
    (premier.document, second_relu.document)
}

#[test]
fn escartefigue_preserve_les_trois_bundles_et_la_seconde_passe() {
    let doc = document("Escartefigue_MCD1_DB2_ZOS.loo");
    for (rect, len0, len2) in [
        (RECT_ESC_1, 800, 592),
        (RECT_ESC_2, 908, 592),
        (RECT_ESC_3, 980, 592),
    ] {
        let forme = forme(titre(&doc, rect));
        assert_eq!(forme.owner.corps.len(), 220);
        assert_eq!(forme.semantics.flags, 6);
        assert_eq!(forme.textes[0].corps.len(), len0);
        assert_eq!(forme.textes[1].corps.len(), 596);
        assert_eq!(forme.textes[2].corps.len(), len2);
    }

    let (octets, warnings) = loo_write::serialize(&doc);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(octets.len(), 321934);
    let relu = verifier_seconde_passe(&octets);
    assert_eq!(bundles(&relu), bundles(&doc));
}

#[test]
fn p9_preserve_les_formes_vides_distinctes_et_les_bases() {
    let doc = document("p9_titre.loo");
    assert_eq!(forme(titre(&doc, RECT_P9_1)).textes[2].corps.len(), 592);
    assert_eq!(forme(titre(&doc, RECT_P9_2)).textes[2].corps.len(), 596);

    let (octets, warnings) = loo_write::serialize(&doc);
    assert!(warnings.is_empty(), "{warnings:?}");
    let relu = verifier_seconde_passe(&octets);
    assert_eq!(bundles(&relu), bundles(&doc));
}

#[test]
fn v47_preserve_les_quatorze_bundles_dans_la_sortie_v51() {
    assert!(version_source_titre_supportee(47));
    assert!(version_source_titre_supportee(51));
    assert!(!version_source_titre_supportee(46));
    assert!(!version_source_titre_supportee(50));
    assert!(!version_source_titre_supportee(52));

    let mut total = 0;
    for (nom, attendus, taille) in [
        ("Introduction-commande.loo", 5, 45116),
        ("Introduction-entreprise.loo", 4, 30182),
        ("Introduction-livre.loo", 2, 23974),
        ("Introduction-potion.loo", 3, 26238),
    ] {
        let doc = document_v47(nom);
        let titres: Vec<_> = doc.illustrations.iter()
            .filter(|ill| matches!(ill, Illustration::Titre { .. }))
            .collect();
        assert_eq!(titres.len(), attendus, "{nom}");
        assert!(titres.iter().all(|ill| forme(ill).version == 47), "{nom}");
        total += titres.len();

        let (octets, warnings) = loo_write::serialize(&doc);
        assert!(!warnings.iter().any(|w| w.contains("forme originale non rejouée")),
            "{nom}: {warnings:?}");
        assert_eq!(octets.len(), taille, "{nom}");
        let (premier, second) = verifier_stabilisation_v47(&octets, nom);
        assert!(bundles(&premier) == bundles(&doc), "{nom}: bundle original différent");
        assert!(bundles(&second) == bundles(&premier), "{nom}: bundle non stable");
        for relu in [&premier, &second] {
            for ill in &relu.illustrations {
                if matches!(ill, Illustration::Titre { .. }) {
                    assert_eq!(forme(ill).version, 51, "{nom}");
                }
            }
        }
    }
    assert_eq!(total, 14);
}

fn edition_texte(doc: &mut Document) {
    match titre_mut(doc, RECT_ESC_1) {
        Illustration::Titre { texte, .. } => texte.push_str("\nLigne ajoutée"),
        _ => unreachable!(),
    }
}

fn edition_style(doc: &mut Document) {
    match titre_mut(doc, RECT_ESC_1) {
        Illustration::Titre { style, .. } => style[0] = 0,
        _ => unreachable!(),
    }
}

fn edition_fond(doc: &mut Document) {
    match titre_mut(doc, RECT_ESC_1) {
        Illustration::Titre { fond, .. } => {
            fond.mode = 0;
            fond.couleur = 0x000000FF;
        }
        _ => unreachable!(),
    }
}

fn edition_fond_livre(doc: &mut Document) {
    match titre_mut(doc, RECT_LIVRE_1) {
        Illustration::Titre { fond, .. } => {
            fond.mode = 0;
            fond.couleur = 0x000000FF;
        }
        _ => unreachable!(),
    }
}

fn edition_deplacement_et_fond(doc: &mut Document) {
    edition_fond(doc);
    edition_deplacement(doc);
}

fn edition_flags(doc: &mut Document) {
    match titre_mut(doc, RECT_ESC_1) {
        Illustration::Titre { flags, .. } => *flags = 7,
        _ => unreachable!(),
    }
}

fn edition_deplacement(doc: &mut Document) {
    let id = titre(doc, RECT_ESC_1).id();
    assert!(doc.deplacer_cible(Cible::Illustration(id), 10.0, 20.0, Formalisme::Mcd));
}

fn edition_redimensionnement(doc: &mut Document) {
    match titre_mut(doc, RECT_ESC_1) {
        Illustration::Titre { x2, .. } => *x2 += 5.0,
        _ => unreachable!(),
    }
}

fn edition_deplacement_livre(doc: &mut Document) {
    let id = titre(doc, RECT_LIVRE_1).id();
    assert!(doc.deplacer_cible(Cible::Illustration(id), 0.0, 90.0, Formalisme::Mcd));
}

fn edition_backlink(doc: &mut Document) {
    match titre_mut(doc, RECT_ESC_1) {
        Illustration::Titre { titre_loo: Some(forme), .. } => forme.textes[0].block[5] = 0,
        _ => {}
    }
}

fn edition_version(doc: &mut Document) {
    match titre_mut(doc, RECT_ESC_1) {
        Illustration::Titre { titre_loo: Some(forme), .. } => forme.version = 50,
        _ => {}
    }
}

fn verifier_repli_generique(nom: &str, edition: fn(&mut Document)) {
    let mut avec_forme = document("Escartefigue_MCD1_DB2_ZOS.loo");
    let mut sans_forme = avec_forme.clone();
    effacer_forme(&mut sans_forme, RECT_ESC_1);
    edition(&mut avec_forme);
    edition(&mut sans_forme);

    let (octets, warnings) = loo_write::serialize(&avec_forme);
    let (generique, warnings_generiques) = loo_write::serialize(&sans_forme);
    assert_eq!(warnings.iter().filter(|w| w.contains("forme originale non rejouée")).count(), 1,
        "{nom}: {warnings:?}");
    assert!(!warnings_generiques.iter().any(|w| w.contains("forme originale non rejouée")),
        "{nom}: {warnings_generiques:?}");
    let premier_ecart = (0..octets.len().min(generique.len()))
        .find(|&i| octets[i] != generique[i]);
    assert!(octets == generique,
        "{nom}: repli différent, longueurs {} / {}, premier écart {premier_ecart:?}",
        octets.len(), generique.len());
    verifier_seconde_passe(&octets);
}

#[test]
fn editions_ou_structure_invalide_reviennent_exactement_au_writer_generique() {
    for (nom, edition) in [
        ("texte", edition_texte as fn(&mut Document)),
        ("style", edition_style),
        ("flags", edition_flags),
        ("redimensionnement", edition_redimensionnement),
        ("backlink", edition_backlink),
        ("version", edition_version),
    ] {
        verifier_repli_generique(nom, edition);
    }
}

#[test]
fn translation_v51_ne_modifie_que_le_rect_du_proprietaire() {
    let doc = document("Escartefigue_MCD1_DB2_ZOS.loo");
    let (base, warnings) = loo_write::serialize(&doc);
    assert!(warnings.is_empty(), "{warnings:?}");
    let base_relu = loo::parse(&base).expect("re-parse base titre");
    assert!(base_relu.avertissements.is_empty(), "{:?}", base_relu.avertissements);
    let forme_base = forme(titre(&base_relu.document, RECT_ESC_1));
    let owner_base = forme_base.owner.corps.clone();
    let rect_source = forme_base.semantics.rect;
    let textes_base = forme_base.textes.clone().map(|t| normalise(t.corps));
    let debut = position_unique(&base, &owner_base);

    let mut deplace = doc.clone();
    edition_deplacement(&mut deplace);
    let (octets, warnings) = loo_write::serialize(&deplace);
    assert!(!warnings.iter().any(|w| w.contains("forme originale non rejouée")), "{warnings:?}");
    assert_eq!(octets.len(), base.len());
    let hors_rect: Vec<_> = (0..octets.len())
        .filter(|&i| octets[i] != base[i] && !(debut + 172..debut + 188).contains(&i))
        .collect();
    assert!(hors_rect.is_empty(), "octets modifiés hors RECT: {hors_rect:?}");
    assert!((0..octets.len()).any(|i| octets[i] != base[i]
        && (debut + 172..debut + 188).contains(&i)), "RECT inchangé");

    let rect_cible = [
        rect_source[0] + 10,
        rect_source[1] + 20,
        rect_source[2] + 10,
        rect_source[3] + 20,
    ];
    let relu = loo::parse(&octets).expect("re-parse titre déplacé");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    let forme_deplacee = forme(titre(&relu.document, rect_cible));
    assert_eq!(forme_deplacee.semantics.rect, rect_cible);
    assert!(normalise_sans_rect(forme_deplacee.owner.corps.clone())
        == normalise_sans_rect(owner_base), "propriétaire modifié hors RECT");
    let textes_deplaces = forme_deplacee.textes.clone().map(|t| normalise(t.corps));
    assert!(textes_deplaces == textes_base, "textes modifiés par la translation");
    let rect_octets: Vec<u8> = rect_cible.iter().flat_map(|v| v.to_le_bytes()).collect();
    assert_eq!(&forme_deplacee.owner.corps[172..188], rect_octets.as_slice());
    verifier_seconde_passe(&octets);
}

#[test]
fn translation_v47_garde_exactement_le_repli_generique() {
    let mut avec_forme = document_v47("Introduction-livre.loo");
    let mut sans_forme = avec_forme.clone();
    effacer_forme(&mut sans_forme, RECT_LIVRE_1);
    edition_deplacement_livre(&mut avec_forme);
    edition_deplacement_livre(&mut sans_forme);

    let (octets, warnings) = loo_write::serialize(&avec_forme);
    let (generique, warnings_generiques) = loo_write::serialize(&sans_forme);
    assert_eq!(warnings.iter().filter(|w| w.contains("forme originale non rejouée")).count(), 1,
        "{warnings:?}");
    assert!(warnings.iter().any(|w| w.contains("rect modifié sans translation v51")),
        "{warnings:?}");
    assert!(!warnings_generiques.iter().any(|w| w.contains("forme originale non rejouée")),
        "{warnings_generiques:?}");
    assert!(octets == generique, "le déplacement v47 doit utiliser l'ancien writer générique");
}

#[test]
fn style_v51_reproduit_la_sonde_originale_after_style() {
    let avant = document_probe("after_shrink.loo");
    let original_apres = document_probe("after_style.loo");
    let fond_avant = forme(titre(&avant, RECT_LIVRE_STYLE)).semantics.fond;
    assert_eq!(fond_avant, TitreFondLoo { mode: 1, couleur: 0x00F0F0F0 });
    let fond_original = forme(titre(&original_apres, RECT_LIVRE_STYLE)).semantics.fond;
    assert_eq!(fond_original, TitreFondLoo { mode: 0, couleur: 0x000000FF });

    let (base, warnings) = loo_write::serialize(&avant);
    assert!(warnings.is_empty(), "{warnings:?}");
    let base_relu = loo::parse(&base).expect("re-parse base style titre");
    assert!(base_relu.avertissements.is_empty(), "{:?}", base_relu.avertissements);
    let owner_base = forme(titre(&base_relu.document, RECT_LIVRE_STYLE)).owner.corps.clone();
    let debut = position_unique(&base, &owner_base);

    let mut edite = avant.clone();
    match titre_mut(&mut edite, RECT_LIVRE_STYLE) {
        Illustration::Titre { fond, .. } => *fond = fond_original,
        _ => unreachable!(),
    }
    let (octets, warnings) = loo_write::serialize(&edite);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(octets.len(), base.len());
    let hors_fond: Vec<_> = (0..octets.len())
        .filter(|&i| octets[i] != base[i]
            && !((debut + 6)..(debut + 8)).contains(&i)
            && !((debut + 36)..(debut + 40)).contains(&i))
        .collect();
    assert!(hors_fond.is_empty(), "octets modifiés hors mode/couleur: {hors_fond:?}");
    assert!((0..octets.len()).any(|i| octets[i] != base[i]
        && (((debut + 6)..(debut + 8)).contains(&i)
            || ((debut + 36)..(debut + 40)).contains(&i))), "fond inchangé");

    let relu = loo::parse(&octets).expect("re-parse titre style");
    assert!(relu.avertissements.is_empty(), "{:?}", relu.avertissements);
    assert_eq!(bundles(&relu.document), bundles(&original_apres),
        "bundles du port différents de la sonde originale after_style");
    verifier_seconde_passe(&octets);
}

#[test]
fn style_v47_garde_exactement_le_repli_generique() {
    let mut avec_forme = document_v47("Introduction-livre.loo");
    let mut sans_forme = avec_forme.clone();
    effacer_forme(&mut sans_forme, RECT_LIVRE_1);
    edition_fond_livre(&mut avec_forme);
    edition_fond_livre(&mut sans_forme);

    let (octets, warnings) = loo_write::serialize(&avec_forme);
    let (generique, warnings_generiques) = loo_write::serialize(&sans_forme);
    assert_eq!(warnings.iter().filter(|w| w.contains("forme originale non rejouée")).count(), 1,
        "{warnings:?}");
    assert!(warnings.iter().any(|w| w.contains("fond modifié sans version v51")),
        "{warnings:?}");
    assert!(!warnings_generiques.iter().any(|w| w.contains("forme originale non rejouée")),
        "{warnings_generiques:?}");
    assert_eq!(octets, generique, "le style v47 doit utiliser l'ancien writer générique");
    verifier_stabilisation_v47(&octets, "style v47");
}

#[test]
fn style_et_translation_combines_gardent_exactement_le_repli_generique() {
    let mut avec_forme = document("Escartefigue_MCD1_DB2_ZOS.loo");
    let mut sans_forme = avec_forme.clone();
    effacer_forme(&mut sans_forme, RECT_ESC_1);
    edition_deplacement_et_fond(&mut avec_forme);
    edition_deplacement_et_fond(&mut sans_forme);

    let (octets, warnings) = loo_write::serialize(&avec_forme);
    let (generique, warnings_generiques) = loo_write::serialize(&sans_forme);
    assert_eq!(warnings.iter().filter(|w| w.contains("forme originale non rejouée")).count(), 1,
        "{warnings:?}");
    assert!(warnings.iter().any(|w| w.contains("rect et fond modifiés simultanément")),
        "{warnings:?}");
    assert!(!warnings_generiques.iter().any(|w| w.contains("forme originale non rejouée")),
        "{warnings_generiques:?}");
    assert_eq!(octets, generique);
    verifier_seconde_passe(&octets);
}

#[test]
fn collage_efface_la_forme_sans_modifier_la_source() {
    let doc = document("Escartefigue_MCD1_DB2_ZOS.loo");
    let source = titre(&doc, RECT_ESC_1);
    let id = source.id();
    let signature_source = signature(source);
    let mut selection = Selection::default();
    selection.illustrations.insert(id);
    let extrait = doc.extraire(&selection);

    let mut cible = Document::neuf();
    let collee = cible.coller(&extrait, 10.0, 20.0).expect("collage titre");
    let ill = cible.illustrations.iter()
        .find(|i| collee.illustrations.contains(&i.id()))
        .expect("titre collé");
    match ill {
        Illustration::Titre { titre_loo, .. } => assert!(titre_loo.is_none()),
        _ => panic!("variante inattendue"),
    }
    assert_eq!(signature(titre(&doc, RECT_ESC_1)), signature_source);
}

#[test]
fn ancien_json_sans_forme_flags_ni_fond_utilise_les_defauts() {
    let doc = document("p9_titre.loo");
    let mut valeur = serde_json::to_value(&doc).expect("JSON document");
    for ill in valeur.as_object_mut().unwrap()
        .get_mut("illustrations").unwrap().as_array_mut().unwrap()
    {
        if let Some(objet) = ill.get_mut("Titre").and_then(|v| v.as_object_mut()) {
            objet.remove("titre_loo");
            objet.remove("flags");
            objet.remove("fond");
        }
    }
    let ancien: Document = serde_json::from_value(valeur).expect("ancien JSON document");
    for ill in &ancien.illustrations {
        if let Illustration::Titre { flags, fond, titre_loo, .. } = ill {
            assert_eq!(*flags, 6);
            assert_eq!(*fond, TitreFondLoo::default());
            assert!(titre_loo.is_none());
        }
    }
    let (_, warnings) = loo_write::serialize(&ancien);
    assert!(!warnings.iter().any(|w| w.contains("forme originale non rejouée")), "{warnings:?}");
}
