//! Test de régression d'import : Looping1.loo doit se recharger tel quel.
//! Lance : cargo test --release

use tuxloop::infra::loo;
use tuxloop::domain::model::{Cardinalite, ContrainteHeritage};

const AVERTISSEMENT_GENERIQUE: &str =
    "SGBD « Générique » sans mode original équivalent : mode brut 0 conservé avec avertissement";

fn fixture() -> Vec<u8> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/Looping1-fixture.loo");
    std::fs::read(p).expect("fixture Looping1-fixture.loo manquante")
}

#[test]
fn looping1_loo_round_trip() {
    let res = loo::parse(&fixture()).expect("parse Looping1.loo");
    let doc = &res.document;

    // 6 entités nommées
    assert_eq!(doc.entites.len(), 6, "nombre d'entités");
    let noms: Vec<&str> = doc.entites.iter().map(|e| e.nom.as_str()).collect();
    for attendu in ["ETUDIANT", "STAGE", "ENTREPRISE", "MAITRE_DE_STAGE", "TUTEUR", "ENSEIGNANT"] {
        assert!(noms.contains(&attendu), "entité manquante : {attendu} (trouvé : {noms:?})");
    }

    // attributs d'ETUDIANT avec leurs vrais noms et types (pas de « ??? »)
    let etu = doc.entites.iter().find(|e| e.nom == "ETUDIANT").unwrap();
    let rubs: Vec<&str> = etu.rubriques.iter().map(|r| r.nom.as_str()).collect();
    assert_eq!(rubs, ["INE", "NOM", "PRENOM", "SPECIALITE"], "rubriques d'ETUDIANT");
    assert!(etu.rubriques[0].identifiant, "INE doit être la clé");
    // INE est VARCHAR(11) dans le script LDD généré par l'application originale
    // (analysis/sample_script.txt) : la taille se lit au champ 34 de l'élément.
    assert_eq!(etu.rubriques[0].type_r.affiche_court(etu.rubriques[0].taille), "VARCHAR(11)");
    let stage = doc.entites.iter().find(|e| e.nom == "STAGE").unwrap();
    let rubs_stage: Vec<&str> = stage.rubriques.iter().map(|r| r.nom.as_str()).collect();
    assert_eq!(rubs_stage, ["IDSTAGE", "SUJET", "DATEDEBUT", "DATEFIN"]);
    assert_eq!(stage.rubriques[0].type_r.affiche_court(stage.rubriques[0].taille), "INT");

    // 5 associations nommées
    assert_eq!(doc.associations.len(), 5, "nombre d'associations");
    let anoms: Vec<&str> = doc.associations.iter().map(|a| a.nom.as_str()).collect();
    for attendu in ["effectuer", "accueullir", "Tutorer", "Encadrer", "employer"] {
        assert!(anoms.iter().any(|n| n.starts_with(attendu)), "association manquante : {attendu} (trouvé : {anoms:?})");
    }

    // 10 liens ; « effectuer » relie ETUDIANT et STAGE avec les cardinalités du
    // fichier : 0,1 et 1,1 (l'ensemble par association doit être respecté)
    assert_eq!(doc.liens.len(), 10, "nombre de liens");
    let eff = doc.associations.iter().find(|a| a.nom.starts_with("effectuer")).unwrap();
    let mut cards: Vec<Cardinalite> = doc.liens.iter()
        .filter(|l| l.association_id == eff.id)
        .map(|l| l.card_entite)
        .collect();
    cards.sort_by_key(|c| c.affiche());
    assert_eq!(cards.len(), 2, "effectuer doit relier 2 entités");
    assert!(cards.contains(&Cardinalite::ZeroUn), "0,1 attendu dans {cards:?}");
    assert!(cards.contains(&Cardinalite::UnUn), "1,1 attendu dans {cards:?}");
    let ents: Vec<&str> = doc.liens.iter()
        .filter(|l| l.association_id == eff.id)
        .map(|l| doc.entite(l.entite_id).unwrap().nom.as_str())
        .collect();
    assert!(ents.contains(&"ETUDIANT") && ents.contains(&"STAGE"), "effectuer relie ETUDIANT et STAGE : {ents:?}");

    // 1 héritage TUTEUR -> ENSEIGNANT (+ MAITRE_DE_STAGE, cf. script LDD original)
    assert_eq!(doc.heritages.len(), 1, "nombre d'héritages");
    let h = &doc.heritages[0];
    let parent = doc.entite(h.parent_id).unwrap().nom.clone();
    assert_eq!(parent, "TUTEUR");
    assert!(h.enfants.iter().any(|&c| doc.entite(c).map(|e| e.nom.as_str()) == Some("ENSEIGNANT")),
        "ENSEIGNANT doit être enfant de TUTEUR");
    assert!(h.enfants.iter().any(|&c| doc.entite(c).map(|e| e.nom.as_str()) == Some("MAITRE_DE_STAGE")),
        "MAITRE_DE_STAGE doit être enfant de TUTEUR");
    assert_eq!(h.contrainte, ContrainteHeritage::ExclusionTotale,
        "contrainte XT (Partition) lue dans l'original");
    assert_eq!(h.nom, "Heritage 2", "nom de l'héritage lu dans le texte slot 0");
}

/// Empreinte sémantique d'un document : ce qui doit survivre à un
/// aller-retour .loo (parse → serialize → parse), indépendamment des ids.
fn empreinte(doc: &tuxloop::domain::model::Document) -> String {
    use tuxloop::domain::model::Document;
    let mut s = String::new();
    let nom_ent = |d: &Document, id: u32| d.entite(id).map(|e| e.nom.as_str()).unwrap_or("?").to_string();
    let nom_asso = |d: &Document, id: u32| d.association(id).map(|a| a.nom.as_str()).unwrap_or("?").to_string();
    let mut ents: Vec<String> = doc.entites.iter().map(|e| {
        let rubs: Vec<String> = e.rubriques.iter()
            .map(|r| format!("{}:{}{}:{}", r.nom, r.type_r.affiche_court(r.taille),
                if r.identifiant { "!" } else { "" }, r.taille.unwrap_or(0)))
            .collect();
        format!("{}@{:.0},{:.0}:{:?}", e.nom, e.x, e.y, rubs)
    }).collect();
    ents.sort();
    s.push_str(&ents.join("|"));
    let mut assos: Vec<String> = doc.associations.iter()
        .map(|a| format!("{}@{:.0},{:.0}", a.nom, a.x, a.y)).collect();
    assos.sort();
    s.push_str("#");
    s.push_str(&assos.join("|"));
    let mut liens: Vec<String> = doc.liens.iter()
        .map(|l| format!("{}-{}:{}/{}", nom_ent(doc, l.entite_id), nom_asso(doc, l.association_id),
            l.card_entite.affiche(), l.card_asso.affiche()))
        .collect();
    liens.sort();
    s.push_str("#");
    s.push_str(&liens.join("|"));
    let mut hers: Vec<String> = doc.heritages.iter().map(|h| {
        let mut enf: Vec<String> = h.enfants.iter().map(|&c| nom_ent(doc, c)).collect();
        enf.sort();
        format!("{}:{:?}:{}:{}:{}:{}:{}:{}", nom_ent(doc, h.parent_id), enf, h.migration_rubriques,
            h.contrainte.affiche(), h.nom, h.commentaire, h.script_sql, h.position)
    }).collect();
    hers.sort();
    s.push_str("#");
    s.push_str(&hers.join("|"));
    s
}

#[test]
fn looping1_loo_ecriture_round_trip() {
    // parse → serialize → parse : le document doit survivre à l'aller-retour.
    let res = loo::parse(&fixture()).expect("parse Looping1.loo");
    let doc1 = &res.document;
    assert!(res.avertissements.is_empty(), "avertissements à la lecture : {:?}", res.avertissements);

    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(doc1);
    // seules les limites documentées v1 peuvent avertir (aucune ici : pas
    // d'illustration tracée, cardinalités association toutes 0,n)
    assert!(avertissements.is_empty(), "avertissements à l'écriture : {avertissements:?}");

    let res2 = loo::parse(&octets).expect("re-parse du fichier écrit");
    assert!(res2.avertissements.is_empty(), "avertissements à la re-lecture : {:?}", res2.avertissements);
    let doc2 = &res2.document;

    assert_eq!(empreinte(doc1), empreinte(doc2), "le document diffère après aller-retour .loo");
    // le script embarqué est preservé tel quel
    assert_eq!(doc1.script, doc2.script, "script LDD preservé");
}

#[test]
fn document_nouveau_round_trip() {
    // un document créé de novo (comme le mode démo) doit s'écrire et se relire
    use tuxloop::domain::model::{Cardinalite, Document, TypeRubrique};
    let mut doc = Document::neuf();
    let e1 = doc.ajouter_entite(150.0, 120.0);
    let rid = doc.next_id();
    if let Some(e) = doc.entite_mut(e1) {
        e.nom = "ETUDIANT".into();
        e.rubriques[0].nom = "INE".into();
        e.rubriques[0].type_r = TypeRubrique::TexteAsciiVariable;
        e.rubriques[0].taille = Some(11);
        e.rubriques.push(tuxloop::domain::model::Rubrique::nouveau(rid, "NOM", TypeRubrique::TexteAsciiVariable, false));
    }
    let e2 = doc.ajouter_entite(150.0, 400.0);
    if let Some(e) = doc.entite_mut(e2) { e.nom = "STAGE".into(); }
    let a1 = doc.ajouter_association(450.0, 200.0);
    if let Some(a) = doc.association_mut(a1) { a.nom = "effectuer".into(); }
    let l1 = doc.ajouter_lien(e1, a1);
    if let Some(l) = doc.liens.iter_mut().find(|l| l.id == l1) {
        l.card_entite = Cardinalite::ZeroUn;
        l.card_asso = Cardinalite::ZeroN;
    }
    let l2 = doc.ajouter_lien(e2, a1);
    if let Some(l) = doc.liens.iter_mut().find(|l| l.id == l2) {
        l.card_entite = Cardinalite::UnUn;
    }
    let h = doc.heritage_parent(e1);
    doc.heritage_ajouter_enfant(h, e2);

    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(&doc);
    assert_eq!(avertissements, vec![AVERTISSEMENT_GENERIQUE.to_string()]);
    let res = loo::parse(&octets).expect("re-parse du document nouveau");
    assert!(res.avertissements.is_empty(), "avertissements re-lecture : {:?}", res.avertissements);
    let doc2 = &res.document;

    assert_eq!(doc2.entites.len(), 2, "2 entités relues");
    assert_eq!(doc2.associations.len(), 1, "1 association relue");
    assert_eq!(doc2.liens.len(), 2, "2 liens relus");
    assert_eq!(doc2.heritages.len(), 1, "1 héritage relu");
    let etu = doc2.entites.iter().find(|e| e.nom == "ETUDIANT").expect("ETUDIANT relue");
    assert_eq!(etu.rubriques[0].type_r.affiche_court(etu.rubriques[0].taille), "VARCHAR(11)",
        "taille INE preservée");
    assert!(etu.rubriques[0].identifiant, "clé INE preservée");
    assert_eq!(etu.rubriques.len(), 2, "2 rubriques ETUDIANT");
    let h2 = &doc2.heritages[0];
    assert_eq!(doc2.entite(h2.parent_id).unwrap().nom, "ETUDIANT", "parent de l'héritage");
    assert!(h2.enfants.iter().any(|&c| doc2.entite(c).unwrap().nom == "STAGE"), "enfant STAGE");
    let eff = doc2.associations.iter().find(|a| a.nom == "effectuer").unwrap();
    let mut cards: Vec<Cardinalite> = doc2.liens.iter()
        .filter(|l| l.association_id == eff.id).map(|l| l.card_entite).collect();
    cards.sort_by_key(|c| c.affiche());
    assert!(cards.contains(&Cardinalite::ZeroUn) && cards.contains(&Cardinalite::UnUn),
        "cardinalités 0,1 et 1,1 preservées : {cards:?}");
}


#[test]
fn heritage_migration_rubriques_round_trip() {
    // Le fichier original a la case décochée (i32 = 0).
    let original = fixture();
    let res = loo::parse(&original).expect("parse Looping1.loo");
    assert_eq!(res.document.heritages.len(), 1);
    assert!(!res.document.heritages[0].migration_rubriques, "case décochée dans l'original");

    // On coche la case dans le modèle puis on réécrit : le parseur doit la
    // relire. Couvre lecture ET écriture du i32 @+0x418 sans dépendre d'un
    // motif d'octets (les rects de l'héritage bougent d'1 px quand
    // l'original ré-enregistre le fichier — le motif codé en dur cassait).
    let mut doc = res.document;
    doc.heritages[0].migration_rubriques = true;
    doc.heritages[0].invalider_semantique_loo();
    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(&doc);
    // Le participant 18 a un arc_point absolu : il doit être régénéré avec un
    // avertissement, jamais rejoué silencieusement après l'invalidation.
    assert_eq!(avertissements.len(), 1, "avertissements : {avertissements:?}");
    assert!(avertissements[0].contains("chaîne du participant 18")
        && avertissements[0].contains("coordonnées absolues invalidées"),
        "avertissements : {avertissements:?}");
    let res2 = loo::parse(&octets).expect("re-parse du fichier écrit");
    assert!(res2.document.heritages[0].migration_rubriques, "case cochée relue après aller-retour");

    // Redécocher puis réécrire : retour à zéro.
    let mut doc3 = res2.document;
    doc3.heritages[0].migration_rubriques = false;
    doc3.heritages[0].invalider_semantique_loo();
    let (octets3, _) = tuxloop::infra::loo_write::serialize(&doc3);
    let res3 = loo::parse(&octets3).expect("re-parse redecoché");
    assert!(!res3.document.heritages[0].migration_rubriques, "case redecochée relue");
}

/// Repère l'élément de contrainte du texte central de l'héritage de
/// Looping1.loo par sa signature (la valeur de 8 octets dupliquée dans les
/// champs 28/29 de l'élément, unique dans le fichier) et renvoie l'offset du
/// champ 51 (code X/T/XT, à +0xdc de l'élément, le motif commençant à +0x74).
fn offset_contrainte_heritage(octets: &[u8]) -> usize {
    let mut motif = Vec::new();
    motif.extend_from_slice(&[0xe7, 0xd5, 0xc4, 0x73, 0x5c, 0xa2, 0xe6, 0x40]);
    motif.extend_from_slice(&[0, 0, 0, 0]);
    motif.extend_from_slice(&[0xe7, 0xd5, 0xc4, 0x73, 0x5c, 0xa2, 0xe6, 0x40]);
    let positions: Vec<usize> = octets.windows(motif.len())
        .enumerate()
        .filter(|(_, w)| *w == motif.as_slice())
        .map(|(i, _)| i)
        .collect();
    assert_eq!(positions.len(), 1,
        "signature de l'élément de contrainte introuvable ou ambiguë : {positions:?}");
    positions[0] + 0x68
}

#[test]
fn heritage_contrainte_round_trip() {
    // Le fichier original porte la contrainte Partition (code 3 → « XT »).
    let original = fixture();
    let res = loo::parse(&original).expect("parse Looping1.loo");
    assert_eq!(res.document.heritages.len(), 1);
    assert_eq!(res.document.heritages[0].contrainte, ContrainteHeritage::ExclusionTotale,
        "contrainte XT lue dans l'original");

    // Chaque code de la boîte « Héritage » de l'original (vérifié sous Wine) :
    // 0 = pas de contrainte, 1 = exclusivité « X », 2 = totalité « T »,
    // 3 = partition « XT ».
    for (code, attendue) in [
        (0i32, ContrainteHeritage::Aucune),
        (1, ContrainteHeritage::Exclusion),
        (2, ContrainteHeritage::Totalite),
        (3, ContrainteHeritage::ExclusionTotale),
    ] {
        let mut copie = original.clone();
        let off = offset_contrainte_heritage(&copie);
        copie[off..off + 4].copy_from_slice(&code.to_le_bytes());
        let res = loo::parse(&copie).expect("parse copie patchée");
        assert_eq!(res.document.heritages[0].contrainte, attendue, "code {code} mal décodé");
    }

    // Aller-retour complet : serialize → re-parse conserve la contrainte.
    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(&res.document);
    assert!(avertissements.is_empty(), "avertissements : {avertissements:?}");
    let res2 = loo::parse(&octets).expect("re-parse du fichier écrit");
    assert_eq!(res2.document.heritages[0].contrainte, ContrainteHeritage::ExclusionTotale,
        "contrainte conservée après aller-retour");
}

/// Fichier produit par l'application original sous Wine après saisie dans la
/// boîte « Héritage » : Nom « MonHeritage », Commentaire « ligne1/ligne2 »,
/// Script SQL « SELECT 1;/SELECT 2; », Position 7 (contrainte XT conservée).
fn fixture_champs() -> Vec<u8> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/heritage_champs.loo");
    std::fs::read(p).expect("fixture heritage_champs.loo manquante")
}

#[test]
fn heritage_champs_dialogue_round_trip() {
    // Lecture des champs de la boîte « Héritage » dans le fichier de l'original.
    let res = loo::parse(&fixture_champs()).expect("parse heritage_champs.loo");
    assert!(res.avertissements.is_empty(), "avertissements : {:?}", res.avertissements);
    assert_eq!(res.document.heritages.len(), 1);
    let h = &res.document.heritages[0];
    assert_eq!(h.nom, "MonHeritage");
    assert_eq!(h.commentaire, "ligne1\nligne2");
    assert_eq!(h.script_sql, "SELECT 1;\nSELECT 2;");
    assert_eq!(h.position, 7);
    assert_eq!(h.contrainte, ContrainteHeritage::ExclusionTotale);

    // Aller-retour : ces valeurs doivent survivre à serialize → re-parse.
    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(&res.document);
    assert!(avertissements.is_empty(), "avertissements : {avertissements:?}");
    let res2 = loo::parse(&octets).expect("re-parse du fichier écrit");
    assert!(res2.avertissements.is_empty(), "avertissements re-lecture : {:?}", res2.avertissements);
    let h2 = &res2.document.heritages[0];
    assert_eq!(h2.nom, "MonHeritage", "nom conservé");
    assert_eq!(h2.commentaire, "ligne1\nligne2", "commentaire conservé");
    assert_eq!(h2.script_sql, "SELECT 1;\nSELECT 2;", "script SQL conservé");
    assert_eq!(h2.position, 7, "position conservée");
    assert_eq!(h2.contrainte, ContrainteHeritage::ExclusionTotale, "contrainte conservée");
}

/// Fichier produit par l'application originale sous Wine avec une illustration
/// de chaque type (2 polylignes Trait de 3 et 2 sommets, 1 chaîne Flèche de
/// 3 sommets, 1 rectangle, 1 ellipse, 1 crayon de 209 points) — voir
/// scratchpad/rea-illus-findings.md pour le format décodé.
fn fixture_illus() -> Vec<u8> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/illustrations.loo");
    std::fs::read(p).expect("fixture illustrations.loo manquante")
}

/// Empreinte géométrique des illustrations (indépendante des ids).
fn empreinte_illustrations(doc: &tuxloop::domain::model::Document) -> Vec<String> {
    use tuxloop::domain::model::Illustration;
    let mut v: Vec<String> = doc.illustrations.iter().map(|i| match i {
        Illustration::Texte { x, y, texte, .. } => format!("T:{:.0},{:.0}:{}", x, y, texte),
        Illustration::Ligne { points, .. } => format!("L:{:?}", points),
        Illustration::Fleche { points, .. } => format!("F:{:?}", points),
        Illustration::Rectangle { x1, y1, x2, y2, .. } => {
            format!("R:{:.0},{:.0},{:.0},{:.0}", x1, y1, x2, y2)
        }
        Illustration::Ellipse { x1, y1, x2, y2, .. } => {
            format!("E:{:.0},{:.0},{:.0},{:.0}", x1, y1, x2, y2)
        }
        Illustration::Crayon { points, .. } => format!("C:{}:{:?}", points.len(), points),
        Illustration::Image { x1, y1, x2, y2, chemin, .. } => {
            format!("I:{:.0},{:.0},{:.0},{:.0}:{}", x1, y1, x2, y2, chemin)
        }
        Illustration::Prof { x1, y1, x2, y2, px, py, .. } => {
            format!("P:{:.0},{:.0},{:.0},{:.0}:{:.0},{:.0}", x1, y1, x2, y2, px, py)
        }
        Illustration::Regle { x1, y1, x2, y2, .. } => {
            format!("Rg:{:.0},{:.0},{:.0},{:.0}", x1, y1, x2, y2)
        }
        Illustration::Titre { x1, y1, x2, y2, texte, .. } => {
            format!("Ti:{:.0},{:.0},{:.0},{:.0}:{}", x1, y1, x2, y2, texte)
        }
        Illustration::Contrainte { x, y, type_contrainte, .. } => {
            format!("Ct:{:.0},{:.0}:{}", x, y, type_contrainte)
        }
        Illustration::Cif { x, y, type_cif, .. } => {
            format!("Cif:{:.0},{:.0}:{}", x, y, type_cif)
        }
    }).collect();
    v.sort();
    v
}

#[test]
fn illustrations_loo_parse() {
    let res = loo::parse(&fixture_illus()).expect("parse illustrations.loo");
    assert!(res.avertissements.is_empty(), "avertissements : {:?}", res.avertissements);
    let doc = &res.document;
    // le MCD de l'échantillon doit aussi être lu (6 entités, 1 héritage XT)
    assert_eq!(doc.entites.len(), 6);
    assert_eq!(doc.heritages.len(), 1);

    let illus = empreinte_illustrations(doc);
    assert_eq!(illus.len(), 6, "6 illustrations attendues : {illus:?}");

    // 2 polylignes CDrawTrait : chaînes de 3 et 2 sommets (vérifié pixel par
    // pixel sous Wine : écran = 2×fichier + (6,149) à zoom 200 %)
    let lignes: Vec<&String> = illus.iter().filter(|s| s.starts_with("L:")).collect();
    assert_eq!(lignes.len(), 2, "2 polylignes attendues : {illus:?}");
    assert!(lignes.iter().any(|s| s.contains("[60.0, 310.0]") && s.contains("[120.0, 500.0]")
        && s.contains("[270.0, 500.0]")), "polyligne 3 sommets : {illus:?}");
    assert!(lignes.iter().any(|s| s.contains("[110.0, 230.0]") && s.contains("[130.0, 290.0]")),
        "polyligne 2 sommets : {illus:?}");

    // 1 chaîne CDrawFleche de 3 sommets (une seule pointe, au dernier sommet)
    let fleches: Vec<&String> = illus.iter().filter(|s| s.starts_with("F:")).collect();
    assert_eq!(fleches.len(), 1, "1 flèche attendue : {illus:?}");
    assert!(fleches[0].contains("[740.0, 540.0]") && fleches[0].contains("[890.0, 530.0]")
        && fleches[0].contains("[900.0, 530.0]"), "sommets de la flèche : {illus:?}");

    // 1 rectangle et 1 ellipse (rects lus en phase 1)
    assert!(illus.iter().any(|s| s == "R:430,260,500,300"), "rectangle : {illus:?}");
    assert!(illus.iter().any(|s| s == "E:290,570,360,630"), "ellipse : {illus:?}");

    // 1 crayon : 209 points relatifs à l'origine (1124,115) — le premier point
    // relatif vaut (0,0), donc le premier point absolu est l'origine elle-même
    let crayons: Vec<&String> = illus.iter().filter(|s| s.starts_with("C:")).collect();
    assert_eq!(crayons.len(), 1, "1 crayon attendu : {illus:?}");
    assert!(crayons[0].starts_with("C:209:"), "209 points attendus : {illus:?}");
    assert!(crayons[0].contains("[1124.0, 115.0]"), "origine du crayon : {illus:?}");
    // dernier point relatif (-13,212) → absolu (1111,327)
    assert!(crayons[0].contains("[1111.0, 327.0]"), "dernier point du crayon : {illus:?}");
}

#[test]
fn illustrations_loo_round_trip() {
    // parse → serialize → parse : la géométrie des illustrations doit survivre.
    let res = loo::parse(&fixture_illus()).expect("parse illustrations.loo");
    let doc1 = &res.document;
    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(doc1);
    assert!(avertissements.is_empty(), "avertissements à l'écriture : {avertissements:?}");
    let res2 = loo::parse(&octets).expect("re-parse du fichier écrit");
    assert!(res2.avertissements.is_empty(), "avertissements re-lecture : {:?}", res2.avertissements);
    assert_eq!(empreinte_illustrations(doc1), empreinte_illustrations(&res2.document),
        "géométrie des illustrations conservée après aller-retour");
}

fn fixture_mcd() -> Vec<u8> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/MCD.loo");
    std::fs::read(p).expect("fixture MCD.loo manquante")
}

/// Collecte (parent, nom, élément brut) de toutes les rubriques d'un document.
fn rubriques_brutes(doc: &tuxloop::domain::model::Document) -> Vec<(String, String, Vec<u8>)> {
    let mut out = Vec::new();
    for e in &doc.entites {
        for r in &e.rubriques {
            out.push((format!("E:{}", e.nom), r.nom.clone(), r.element_loo.clone().unwrap_or_default()));
        }
    }
    for a in &doc.associations {
        for r in &a.rubriques {
            out.push((format!("A:{}", a.nom), r.nom.clone(), r.element_loo.clone().unwrap_or_default()));
        }
    }
    out
}

#[test]
fn rubriques_element_55_champs_preserves() {
    // MCD.loo contient des variations réelles que les gabarits ne reproduisent
    // pas : champ 31 = 2 (country), champ 4 = 1 sur une rubrique entière non
    // clé (industry_code), champ 34 = 80/30, doubles OLE variables (dates).
    // L'aller-retour .loo doit préserver les 55 champs à l'octet près.
    let res = loo::parse(&fixture_mcd()).expect("parse MCD.loo");
    let doc1 = &res.document;
    let avant = rubriques_brutes(doc1);
    assert!(!avant.is_empty(), "aucune rubrique dans MCD.loo");
    assert!(avant.iter().all(|(_, _, b)| !b.is_empty()), "élément brut manquant");

    let (octets, _avertissements) = tuxloop::infra::loo_write::serialize(doc1);
    let res2 = loo::parse(&octets).expect("re-parse du fichier écrit");
    let apres = rubriques_brutes(&res2.document);

    assert_eq!(avant.len(), apres.len(), "nombre de rubriques après aller-retour");
    for (pa, na, ba) in &avant {
        let trouve = apres.iter().find(|(p, n, _)| p == pa && n == na)
            .unwrap_or_else(|| panic!("rubrique disparue : {pa} / {na}"));
        assert_eq!(ba, &trouve.2, "élément 55 champs modifié pour {pa} / {na}");
    }
}

#[test]
fn reemet_element_patched_seulement_sur_les_champs_edites() {
    use tuxloop::domain::model::TypeRubrique;
    let res = loo::parse(&fixture_mcd()).expect("parse MCD.loo");
    // victime_id : rubrique clé (champ 1 = 1) de VICTIME, VARCHAR (champ 34)
    let rub = res.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "victim_id")
        .expect("rubrique victim_id dans MCD.loo");
    let brut = rub.element_loo.clone().expect("élément brut de victim_id");

    // 1) sans édition : réémission byte-identique
    let sortie = loo::reemet_element(&brut, rub).expect("réémission sans édition");
    assert_eq!(sortie, brut, "réémission sans édition doit être identique");

    // 2) nom remplacé par un plus court : seul le BOM du nom (champ 2) change,
    //    le préfixe (champ 1) et tout ce qui suit le nom sont intacts.
    //    BOM = [FF][FE FF][compteur 1 o si n < 0xFF][UTF-16LE] → 4 + 2n octets.
    let mut rub2 = rub.clone();
    rub2.nom = "X".into();
    let sortie2 = loo::reemet_element(&brut, &rub2).expect("réémission avec nom patché");
    let l_ancien = rub.nom.encode_utf16().count();
    let l_nouveau = 1usize;
    assert!(l_ancien < 0xFF, "nom court attendu");
    let fin_bom_ancien = 4 + 4 + 2 * l_ancien;   // champ 1 (4 o) + BOM nom
    let fin_bom_nouveau = 4 + 4 + 2 * l_nouveau;
    assert_eq!(&sortie2[..4], &brut[..4], "champ 1 (identifiant) inchangé");
    assert_eq!(&sortie2[fin_bom_nouveau..], &brut[fin_bom_ancien..],
        "tous les champs après le nom doivent être préservés à l'octet près");
    assert_eq!(sortie2.len(), brut.len() - 2 * (l_ancien - l_nouveau), "longueur ajustée");

    // 3) changement de type : None → l'appelant régénère depuis un gabarit
    let mut rub3 = rub.clone();
    rub3.type_r = TypeRubrique::Entier;
    assert!(loo::reemet_element(&brut, &rub3).is_none(),
        "changement de type doit renvoyer None");
    // 4) flux tronqué : None
    assert!(loo::reemet_element(&brut[..brut.len() - 10], rub).is_none(),
        "flux tronqué doit renvoyer None");
}

#[test]
fn commentaire_rubrique_lu_et_preserve() {
    // Sonde créée dans l'original sous Wine : la rubrique `region` de VICTIME
    // porte le commentaire « ZZCOMMENT123 » (champ 47, mem 0xf8) et est passée
    // clé (champ 1 = 1). Le port doit lire le commentaire et le préserver
    // à l'octet près à la réécriture.
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/scratchpad/sonde_rubrique.loo");
    let octets = std::fs::read(p).expect("fixture sonde_rubrique.loo manquante");
    let res = loo::parse(&octets).expect("parse sonde_rubrique.loo");
    let region = res.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "region")
        .expect("rubrique region");
    assert_eq!(region.commentaire, "ZZCOMMENT123", "commentaire lu au champ 47");
    assert!(region.identifiant, "region est passée clé dans la sonde");

    let (sortie, _) = tuxloop::infra::loo_write::serialize(&res.document);
    let res2 = loo::parse(&sortie).expect("re-parse");
    let region2 = res2.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "region")
        .expect("rubrique region après aller-retour");
    assert_eq!(region2.commentaire, "ZZCOMMENT123", "commentaire préservé");
    assert_eq!(region.element_loo, region2.element_loo, "élément byte-identique");

    // édition du commentaire : le patch du champ 47 doit s'appliquer sans
    // toucher aux autres champs (clé, taille, dates OLE…)
    let mut doc3 = res2.document;
    for e in doc3.entites.iter_mut() {
        for r in e.rubriques.iter_mut() {
            if r.nom == "region" { r.commentaire = "AUTRE".into(); }
        }
    }
    let (sortie3, _) = tuxloop::infra::loo_write::serialize(&doc3);
    let res3 = loo::parse(&sortie3).expect("re-parse après édition");
    let region3 = res3.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "region")
        .expect("rubrique region après édition");
    assert_eq!(region3.commentaire, "AUTRE", "commentaire édité relu");
    assert!(region3.identifiant, "clé préservée après édition du commentaire");
    assert_eq!(region3.taille, Some(30), "taille préservée après édition du commentaire");
}

#[test]
fn not_null_et_unique_lus_et_preserves() {
    // Sonde 2 (sauvée par l'original sous Wine) : region a NOT NULL et UNIQUE
    // cochés (champs 22 et 23), commentaire ZZCOMMENT1234, Identifiant décoché.
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/scratchpad/sonde_rt.loo");
    let octets = std::fs::read(p).expect("fixture sonde_rt.loo manquante");
    let res = loo::parse(&octets).expect("parse sonde_rt.loo");
    let region = res.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "region")
        .expect("rubrique region");
    assert!(region.not_null, "NOT NULL lu au champ 22");
    assert!(region.unique, "UNIQUE lu au champ 23");
    assert!(!region.identifiant, "Identifiant décoché dans la sonde 2");
    assert_eq!(region.commentaire, "ZZCOMMENT1234");

    // aller-retour : les cases sont préservées à l'octet près
    let (sortie, _) = tuxloop::infra::loo_write::serialize(&res.document);
    let res2 = loo::parse(&sortie).expect("re-parse");
    let region2 = res2.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "region")
        .expect("region après aller-retour");
    assert!(region2.not_null && region2.unique, "cases préservées");
    assert_eq!(region.element_loo, region2.element_loo, "élément byte-identique");
}

#[test]
fn champs_logique_collation_complement_lus_et_preserves() {
    // Sonde 3 (sauvée par l'original sous Wine) : la rubrique `government` de
    // VICTIME porte nom logique « ZZLOGICAL » (champ 10), collation « ZZCOLL »
    // (champ 6) et complément « ZZCOMP » (champ 11).
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/scratchpad/sonde3.loo");
    let octets = std::fs::read(p).expect("fixture sonde3.loo manquante");
    let res = loo::parse(&octets).expect("parse sonde3.loo");
    let g = res.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "government")
        .expect("rubrique government");
    assert_eq!(g.nom_logique, "ZZLOGICAL", "nom logique lu au champ 10");
    assert_eq!(g.collation, "ZZCOLL", "collation lue au champ 6");
    assert_eq!(g.complement, "ZZCOMP", "complément lu au champ 11");

    let (sortie, _) = tuxloop::infra::loo_write::serialize(&res.document);
    let res2 = loo::parse(&sortie).expect("re-parse");
    let g2 = res2.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "government")
        .expect("government après aller-retour");
    assert_eq!(g2.nom_logique, "ZZLOGICAL");
    assert_eq!(g2.collation, "ZZCOLL");
    assert_eq!(g2.complement, "ZZCOMP");
    assert_eq!(g.element_loo, g2.element_loo, "élément byte-identique");
}

#[test]
fn nouveau_commentaire_ecrit_dans_gabarit() {
    // Une rubrique créée dans le port avec un commentaire (chemin gabarit) :
    // le BOM du commentaire doit être inséré au champ 47 et se relire.
    use tuxloop::domain::model::{Document, TypeRubrique};
    let mut doc = Document::neuf();
    let e1 = doc.ajouter_entite(150.0, 120.0);
    let rid = doc.next_id();
    if let Some(e) = doc.entite_mut(e1) {
        e.nom = "TEST".into();
        e.rubriques.clear();
        let mut r = tuxloop::domain::model::Rubrique::nouveau(rid, "CODE", TypeRubrique::TexteAsciiVariable, false);
        r.commentaire = "mon commentaire".into();
        r.nom_logique = "Code logique".into();
        r.collation = "FR".into();
        r.complement = "compl".into();
        e.rubriques.push(r);
    }
    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(&doc);
    assert_eq!(avertissements, vec![AVERTISSEMENT_GENERIQUE.to_string()]);
    let res = loo::parse(&octets).expect("re-parse");
    let r = &res.document.entites[0].rubriques[0];
    assert_eq!(r.nom, "CODE");
    assert_eq!(r.commentaire, "mon commentaire", "commentaire relu après écriture gabarit");
    assert_eq!(r.nom_logique, "Code logique", "nom logique relu (gabarit)");
    assert_eq!(r.collation, "FR", "collation relue (gabarit)");
    assert_eq!(r.complement, "compl", "complément relu (gabarit)");
    assert_eq!(r.type_r, TypeRubrique::TexteAsciiVariable);
}

#[test]
fn taille_char_lue_au_champ_31() {
    // Règle vérifiée sous Wine sur MCD.loo : l'original affiche CHAR(2) pour
    // `country` (c31=2, c34=50, texte fixe) et VARCHAR(11) pour INE de
    // Looping1.loo (c31=50, c34=11, texte variable).
    use tuxloop::domain::model::TypeRubrique;

    let res = loo::parse(&fixture_mcd()).expect("parse MCD.loo");
    let country = res.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "country")
        .expect("rubrique country dans MCD.loo");
    assert_eq!(country.type_r, TypeRubrique::TexteAsciiFixe, "country est un CHAR");
    assert_eq!(country.taille, Some(2), "taille de country lue au champ 31");
    assert_eq!(country.type_r.affiche_court(country.taille), "CHAR(2)");

    let res1 = loo::parse(&fixture()).expect("parse Looping1.loo");
    let ine = res1.document.entites.iter()
        .flat_map(|e| e.rubriques.iter())
        .find(|r| r.nom == "INE")
        .expect("rubrique INE dans Looping1.loo");
    assert_eq!(ine.type_r.affiche_court(ine.taille), "VARCHAR(11)",
        " INE reste lu au champ 34 (texte variable)");
}

#[test]
fn nouvelle_rubrique_char_ecrite_au_champ_31() {
    // Une rubrique CHAR créée dans le port (chemin gabarit) doit écrire sa
    // taille au champ 31 pour que l'original l'affiche correctement, et se
    // relire avec la même taille.
    use tuxloop::domain::model::{Document, TypeRubrique};
    let mut doc = Document::neuf();
    let e1 = doc.ajouter_entite(150.0, 120.0);
    let rid = doc.next_id();
    if let Some(e) = doc.entite_mut(e1) {
        e.nom = "TEST".into();
        e.rubriques.clear();
        let mut r = tuxloop::domain::model::Rubrique::nouveau(rid, "CODE", TypeRubrique::TexteAsciiFixe, false);
        r.taille = Some(7);
        e.rubriques.push(r);
    }
    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(&doc);
    assert_eq!(avertissements, vec![AVERTISSEMENT_GENERIQUE.to_string()]);
    let res = loo::parse(&octets).expect("re-parse");
    let r = &res.document.entites[0].rubriques[0];
    assert_eq!(r.nom, "CODE");
    assert_eq!(r.type_r, TypeRubrique::TexteAsciiFixe);
    assert_eq!(r.taille, Some(7), "taille CHAR(7) relue au champ 31");
    assert_eq!(r.type_r.affiche_court(r.taille), "CHAR(7)");
}

#[test]
fn polylignes_courbes_fixture_round_trip() {
    // Looping1-fixture.loo contient les tracés multi-sommets dessinés sous
    // l'original (geste décrit par l'utilisateur) : une chaîne Flèche de
    // 4 sommets et une chaîne Trait de 5 sommets, stockées sommets seuls
    // (la courbe est un rendu, pas une donnée du fichier — voir RE :
    // scratchpad/lignes_courbes.loo, aucun paramètre de courbe stocké).
    let res = loo::parse(&fixture()).expect("parse Looping1-fixture.loo");
    assert!(res.avertissements.is_empty(), "avertissements : {:?}", res.avertissements);
    let doc1 = &res.document;
    let illus = empreinte_illustrations(doc1);

    // les deux chaînes exactes relevées dans le fichier (coordonnées fichier)
    assert!(illus.iter().any(|s| s == "F:[[120.0, 500.0], [280.0, 570.0], [330.0, 500.0], [360.0, 520.0]]"),
        "chaîne Flèche 4 sommets : {illus:?}");
    assert!(illus.iter().any(|s| s == "L:[[690.0, 430.0], [780.0, 540.0], [980.0, 530.0], [950.0, 590.0], [850.0, 630.0]]"),
        "chaîne Trait 5 sommets : {illus:?}");

    // aller-retour : les sommets doivent survivre à serialize → re-parse
    let (octets, avertissements) = tuxloop::infra::loo_write::serialize(doc1);
    assert!(avertissements.is_empty(), "avertissements à l'écriture : {avertissements:?}");
    let res2 = loo::parse(&octets).expect("re-parse du fichier écrit");
    assert!(res2.avertissements.is_empty(), "avertissements re-lecture : {:?}", res2.avertissements);
    assert_eq!(empreinte_illustrations(doc1), empreinte_illustrations(&res2.document),
        "sommets des tracés conservés après aller-retour");
}
