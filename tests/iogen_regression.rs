//! Tests de régression de la génération LDD/MLD (domain::iogen).
//! Références directes : captures Wine `scratchpad/wine_fixture_current.png`
//! et `scratchpad/wine_looping1_original.png`. Le script embarqué
//! `analysis/sample_script.txt` est historique : il ne correspond plus à l'état
//! actuel des rubriques et ne sert pas d'oracle exact.

use tuxloop::domain::iogen::{mld_textuel, script_ldd};
use tuxloop::domain::model::{
    Association, Cardinalite, ContrainteHeritage, Document, Entite, Heritage, Illustration, Lien,
    Rubrique, SgbD, TypeRubrique,
};
use tuxloop::infra::loo;

fn fixture(nom: &str) -> Vec<u8> {
    let p = format!("{}/tests/fixtures/{}", env!("CARGO_MANIFEST_DIR"), nom);
    std::fs::read(&p).expect("fixture manquante")
}

fn parse_doc(nom: &str) -> Document {
    loo::parse(&fixture(nom)).expect("parse").document
}

/// Extrait le bloc « CREATE TABLE <nom> ( ... ); » du script.
fn extrait_table(script: &str, nom: &str) -> String {
    let debut = format!("CREATE TABLE {} (", nom);
    let i = script
        .find(&debut)
        .unwrap_or_else(|| panic!("table {nom} absente\n{script}"));
    let fin = script[i..].find(");").expect("fin de table") + i + 2;
    script[i..fin].to_string()
}

/// Vérifie que toute table référencée (REFERENCES X) est créée avant la table courante.
fn verifie_ordre_topologique(script: &str) {
    let mut positions: Vec<(String, usize)> = Vec::new(); // (table, offset de CREATE)
    let mut reste = script;
    let mut base = 0;
    while let Some(i) = reste.find("CREATE TABLE ") {
        let nom = reste[i + 13..]
            .split('(')
            .next()
            .unwrap()
            .trim()
            .to_string();
        positions.push((nom, base + i));
        base += i + 13;
        reste = &reste[i + 13..];
    }
    for (nom, pos) in &positions {
        let bloc_fin = script[*pos..].find(");").expect("fin") + *pos;
        let bloc = &script[*pos..bloc_fin];
        let mut r = bloc;
        while let Some(j) = r.find("REFERENCES ") {
            let cible = r[j + 11..].split('(').next().unwrap().trim().to_string();
            let pos_cible = positions
                .iter()
                .find(|(n, _)| n == &cible)
                .unwrap_or_else(|| panic!("table référencée {cible} absente"))
                .1;
            assert!(pos_cible < *pos, "{cible} doit être créée avant {nom}");
            r = &r[j + 11..];
        }
    }
}

/// Vérifie l'ordre de création des tables observées dans les captures Wine.
fn verifie_ordre_tables(script: &str, noms: &[&str]) {
    let positions: Vec<usize> = noms
        .iter()
        .map(|nom| {
            let marqueur = format!("CREATE TABLE {nom} ");
            script
                .find(&marqueur)
                .unwrap_or_else(|| panic!("table {nom} absente\n{script}"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|w| w[0] < w[1]),
        "ordre des tables incorrect\n{script}"
    );
}

fn verifie_ordre_fragments(texte: &str, fragments: &[&str]) {
    let positions: Vec<usize> = fragments
        .iter()
        .map(|fragment| {
            texte
                .find(fragment)
                .unwrap_or_else(|| panic!("fragment absent : {fragment}\n{texte}"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|w| w[0] < w[1]),
        "ordre incorrect pour {fragments:?}\n{texte}"
    );
}

#[test]
fn looping1_ldd_semantique() {
    // Capture scratchpad/wine_fixture_current.png : migration=0 et aucun
    // identifiant propre dans les enfants -> la clé du parent devient PK/FK.
    let doc = parse_doc("Looping1-fixture.loo");
    let script = script_ldd(&doc);
    verifie_ordre_tables(
        &script,
        &[
            "ETUDIANT",
            "ENTREPRISE",
            "TUTEUR",
            "ENSEIGNANT",
            "MAITRE_DE_STAGE",
            "STAGE",
        ],
    );

    let stage = extrait_table(&script, "STAGE");
    for attendu in [
        "IDSTAGE INT",
        "INE VARCHAR(11) NOT NULL",
        "SIRET VARCHAR(14) NOT NULL",
        "IDTUTEUR INT NOT NULL",
        "IDTUTEUR_1 INT NOT NULL",
        "PRIMARY KEY (IDSTAGE)",
        "UNIQUE (INE)",
        "FOREIGN KEY (INE) REFERENCES ETUDIANT (INE)",
        "FOREIGN KEY (SIRET) REFERENCES ENTREPRISE (SIRET)",
        "FOREIGN KEY (IDTUTEUR) REFERENCES ENSEIGNANT (IDTUTEUR)",
        "FOREIGN KEY (IDTUTEUR_1) REFERENCES MAITRE_DE_STAGE (IDTUTEUR)",
    ] {
        assert!(
            stage.contains(attendu),
            "manquant dans STAGE : {attendu}\n{stage}"
        );
    }
    for interdit in [
        "DEPARTEMENT VARCHAR",
        "FONCTION VARCHAR",
        "IDENSEIGNANT",
        "IDMAITRE",
    ] {
        assert!(
            !stage.contains(interdit),
            "colonne obsolète {interdit}\n{stage}"
        );
    }
    verifie_ordre_fragments(
        &stage,
        &[
            "INE VARCHAR",
            "SIRET VARCHAR",
            "IDTUTEUR INT NOT NULL",
            "IDTUTEUR_1 INT NOT NULL",
        ],
    );
    // La capture Wine montre PRIMARY KEY, puis UNIQUE, puis les FK.
    verifie_ordre_fragments(
        &stage,
        &["PRIMARY KEY (IDSTAGE)", "UNIQUE (INE)", "FOREIGN KEY (INE)"],
    );

    let mds = extrait_table(&script, "MAITRE_DE_STAGE");
    for attendu in [
        "IDTUTEUR INT NOT NULL",
        "FONCTION VARCHAR(80) NOT NULL",
        "SIRET VARCHAR(14) NOT NULL",
        "PRIMARY KEY (IDTUTEUR)",
        "FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)",
        "FOREIGN KEY (SIRET) REFERENCES ENTREPRISE (SIRET)",
    ] {
        assert!(
            mds.contains(attendu),
            "manquant dans MAITRE_DE_STAGE : {attendu}\n{mds}"
        );
    }
    assert!(
        !mds.contains("UNIQUE (IDTUTEUR)"),
        "AK redondante avec la PK\n{mds}"
    );
    verifie_ordre_fragments(
        &mds,
        &["IDTUTEUR INT NOT NULL", "FONCTION VARCHAR", "SIRET VARCHAR"],
    );

    let ens = extrait_table(&script, "ENSEIGNANT");
    assert!(ens.contains("PRIMARY KEY (IDTUTEUR)"), "{ens}");
    assert!(
        ens.contains("FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)"),
        "{ens}"
    );
    assert!(
        !ens.contains("UNIQUE (IDTUTEUR)"),
        "AK redondante avec la PK\n{ens}"
    );

    assert!(
        !script.contains(",\r\n);"),
        "virgule traînante dans\n{script}"
    );
    assert!(
        !script.contains(",\n);"),
        "virgule traînante dans\n{script}"
    );
    verifie_ordre_topologique(&script);
}

#[test]
fn looping1_original_ldd_semantique() {
    // Capture scratchpad/wine_looping1_original.png : les rubriques enfants
    // SONT identifiants -> chacune garde sa PK ; la FK parent est UNIQUE (XT).
    let doc = parse_doc("loo samples/Looping1.loo");
    // Mode brut 0 : les attentes VARCHAR/INT de la capture original-runtime
    // exercent bien la branche Access, pas seulement le repli Générique.
    assert_eq!(doc.sgbd, SgbD::Access);
    let script = script_ldd(&doc);
    verifie_ordre_tables(
        &script,
        &[
            "ETUDIANT",
            "ENTREPRISE",
            "TUTEUR",
            "ENSEIGNANT",
            "MAITRE_DE_STAGE",
            "STAGE",
        ],
    );

    let ens = extrait_table(&script, "ENSEIGNANT");
    for attendu in [
        "DEPARTEMENT VARCHAR(50)",
        "IDTUTEUR INT NOT NULL",
        "PRIMARY KEY (DEPARTEMENT)",
        "UNIQUE (IDTUTEUR)",
        "FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)",
    ] {
        assert!(
            ens.contains(attendu),
            "manquant dans ENSEIGNANT : {attendu}\n{ens}"
        );
    }
    verifie_ordre_fragments(&ens, &["DEPARTEMENT VARCHAR", "IDTUTEUR INT NOT NULL"]);
    verifie_ordre_fragments(
        &ens,
        &[
            "PRIMARY KEY (DEPARTEMENT)",
            "UNIQUE (IDTUTEUR)",
            "FOREIGN KEY (IDTUTEUR)",
        ],
    );

    let mds = extrait_table(&script, "MAITRE_DE_STAGE");
    for attendu in [
        "FONCTION VARCHAR(80)",
        "SIRET VARCHAR(14) NOT NULL",
        "IDTUTEUR INT NOT NULL",
        "PRIMARY KEY (FONCTION)",
        "UNIQUE (IDTUTEUR)",
        "FOREIGN KEY (SIRET) REFERENCES ENTREPRISE (SIRET)",
        "FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)",
    ] {
        assert!(
            mds.contains(attendu),
            "manquant dans MAITRE_DE_STAGE : {attendu}\n{mds}"
        );
    }
    verifie_ordre_fragments(
        &mds,
        &["FONCTION VARCHAR", "SIRET VARCHAR", "IDTUTEUR INT NOT NULL"],
    );
    verifie_ordre_fragments(
        &mds,
        &[
            "PRIMARY KEY (FONCTION)",
            "UNIQUE (IDTUTEUR)",
            "FOREIGN KEY (SIRET)",
            "FOREIGN KEY (IDTUTEUR)",
        ],
    );

    let stage = extrait_table(&script, "STAGE");
    for attendu in [
        "PRIMARY KEY (IDSTAGE)",
        "UNIQUE (INE)",
        "FOREIGN KEY (INE) REFERENCES ETUDIANT (INE)",
        "FOREIGN KEY (SIRET) REFERENCES ENTREPRISE (SIRET)",
        "FOREIGN KEY (DEPARTEMENT) REFERENCES ENSEIGNANT (DEPARTEMENT)",
        "FOREIGN KEY (FONCTION) REFERENCES MAITRE_DE_STAGE (FONCTION)",
    ] {
        assert!(
            stage.contains(attendu),
            "manquant dans STAGE : {attendu}\n{stage}"
        );
    }
    // Ordre des colonnes visible dans la capture : il suit les liens récepteurs
    // (accueullir, Tutorer, effectuer, Encadrer), pas l'ordre des associations.
    verifie_ordre_fragments(
        &stage,
        &[
            "IDSTAGE INT",
            "SUJET VARCHAR",
            "DATEDEBUT DATE",
            "DATEFIN DATE",
            "SIRET VARCHAR",
            "DEPARTEMENT VARCHAR",
            "INE VARCHAR",
            "FONCTION VARCHAR",
        ],
    );
    assert!(
        !stage.contains("IDTUTEUR_1"),
        "les enfants gardent leurs propres clés\n{stage}"
    );
    verifie_ordre_topologique(&script);
}

#[test]
fn looping1_mld_textuel() {
    // Cohérent avec la capture LDD de la fixture : clé parent PK/FK dans les
    // enfants, puis deux migrations IDTUTEUR dans STAGE.
    let doc = parse_doc("Looping1-fixture.loo");
    let mld = mld_textuel(&doc);
    assert!(
        mld.contains(
            "STAGE (IDSTAGE, SUJET, DATEDEBUT, DATEFIN, #INE, #SIRET, #IDTUTEUR, #IDTUTEUR_1)"
        ),
        "ligne STAGE du MLD textuel\n{mld}"
    );
    assert!(
        mld.contains("MAITRE_DE_STAGE (#IDTUTEUR, FONCTION, #SIRET)"),
        "{mld}"
    );
    assert!(mld.contains("ENSEIGNANT (#IDTUTEUR, DEPARTEMENT)"), "{mld}");
}

#[test]
fn looping1_original_mld_textuel() {
    let doc = parse_doc("loo samples/Looping1.loo");
    let mld = mld_textuel(&doc);
    assert!(mld.contains("ENSEIGNANT (DEPARTEMENT, #IDTUTEUR)"), "{mld}");
    assert!(
        mld.contains("MAITRE_DE_STAGE (FONCTION, #SIRET, #IDTUTEUR)"),
        "{mld}"
    );
    assert!(
        mld.contains(
            "STAGE (IDSTAGE, SUJET, DATEDEBUT, DATEFIN, #SIRET, #DEPARTEMENT, #INE, #FONCTION)"
        ),
        "ligne STAGE du MLD textuel original\n{mld}"
    );
}

#[test]
fn mcd_loo_correspondance_et_absorption() {
    let doc = parse_doc("MCD.loo");
    let script = script_ldd(&doc);

    // associations n,n → tables de correspondance portant les deux FK
    for (table, refs) in [
        ("INCIDENT_ACTION", ["ACTION", "INCIDENT"]),
        ("INCIDENT_ACTEUR", ["ACTEUR", "INCIDENT"]),
        ("INCIDENT_ACTIF", ["ACTIF", "INCIDENT"]),
        ("INCIDENT_DONNEE", ["DONNEE", "INCIDENT"]),
    ] {
        let bloc = extrait_table(&script, table);
        for r in refs {
            assert!(
                bloc.contains(&format!("REFERENCES {r} ")),
                "{table} doit référencer {r}\n{bloc}"
            );
        }
        // PK = les deux clés migrées
        assert!(bloc.contains("PRIMARY KEY"), "{table} sans PK\n{bloc}");
    }

    // absorption : INCIDENT (1,1) reçoit la clé de VICTIME (1,n)
    let inc = extrait_table(&script, "INCIDENT");
    assert!(
        inc.contains("VICTIM_ID VARCHAR(50) NOT NULL"),
        "FK VICTIME absente\n{inc}"
    );
    assert!(inc.contains("REFERENCES VICTIME (VICTIM_ID)"), "{inc}");

    // taille lue au bon champ : country est CHAR(2) dans l'original (champ 31
    // de l'élément, vérifié sous Wine) et non CHAR(50) (champ 34) ; sans case
    // NOT NULL cochée (champ 22 = 0 dans MCD.loo), la colonne est NULLable
    let vic = extrait_table(&script, "VICTIME");
    assert!(
        vic.contains("    COUNTRY CHAR(2),"),
        "country doit être CHAR(2) NULLable\n{vic}"
    );
    assert!(
        !vic.contains("COUNTRY CHAR(2) NOT NULL"),
        "country sans case NOT NULL\n{vic}"
    );

    verifie_ordre_topologique(&script);
}

/// Document synthétique : absorption 1,1, FK NULLable, héritage sans virgule traînante.
fn doc_synthetique() -> Document {
    let entite = |id: u32, nom: &str, pk: &str| Entite {
        id,
        nom: nom.into(),
        commentaire: String::new(),
        x: 0.0,
        y: 0.0,
        largeur: 150.0,
        hauteur_stockee: None,
        uml_loo: None,
        slot2_csl1_loo: None,
        textes_loo: None,
        rubriques: vec![Rubrique::nouveau(id * 100, pk, TypeRubrique::Entier, true)],
    };
    let lien = |id: u32, e: u32, a: u32, c: Cardinalite| Lien {
        id,
        entite_id: e,
        association_id: a,
        card_entite: c,
        card_asso: Cardinalite::ZeroN,
        points: Vec::new(),
        role_libelle: String::new(),
        role_afficher: false,
        identifiant_relatif: false,
        card_min: None,
        card_max: None,
        suffixer_cles: false,
        renommer_cle: false,
        lissage: false,
        layout_loo: None,
        chain_loo: None,
    };
    Document {
        sgbd: Default::default(),
        mode_sgbd_loo: None,
        couleurs: tuxloop::domain::model::default_couleurs_doc(),
        mode_mcd: 0,
        mode_uml: 0,
        blob_orig: None,
        zooms_orig: None,
        parametres_loo: None,
        arrondi_asso: [60, 60],
        hauteur_entete: 30,
        hauteur_entete_uml: 30,
        ombre_decalage: 5,
        notation: 0,
        suivant_id: 100,
        version: 51,
        grille: 10,
        entites: vec![
            entite(1, "A", "IA"),
            entite(2, "B", "IB"),
            entite(3, "C", "IC"),
            entite(4, "D", "IDD"),
            entite(5, "P", "IP"),
            Entite {
                id: 6,
                nom: "E".into(),
                commentaire: String::new(),
                x: 0.0,
                y: 0.0,
                largeur: 150.0,
                hauteur_stockee: None,
                uml_loo: None,
                slot2_csl1_loo: None,
                textes_loo: None,
                rubriques: vec![
                    {
                        // case NOT NULL + UNIQUE cochées (champs 22/23)
                        let mut x =
                            Rubrique::nouveau(600, "X", TypeRubrique::TexteAsciiVariable, false);
                        x.not_null = true;
                        x.unique = true;
                        x
                    },
                    // sans case : NULLable, pas de contrainte UNIQUE
                    Rubrique::nouveau(601, "Y", TypeRubrique::TexteAsciiVariable, false),
                ],
            },
        ],
        associations: vec![
            Association {
                id: 7,
                nom: "R".into(),
                commentaire: String::new(),
                x: 0.0,
                y: 0.0,
                largeur: 120.0,
                hauteur: 40.0,
                rubriques: vec![],
                marge: 10,
                flag_rendu: 0,
                slot2_csl1_loo: None,
                textes_loo: None,
            },
            Association {
                id: 8,
                nom: "S".into(),
                commentaire: String::new(),
                x: 0.0,
                y: 0.0,
                largeur: 120.0,
                hauteur: 40.0,
                rubriques: vec![],
                marge: 10,
                flag_rendu: 0,
                slot2_csl1_loo: None,
                textes_loo: None,
            },
        ],
        liens: vec![
            // R : A (0,1) — B (1,1) → B reçoit la clé de A + UNIQUE
            lien(9, 1, 7, Cardinalite::ZeroUn),
            lien(10, 2, 7, Cardinalite::UnUn),
            // S : C (0,1) — D (0,n) → C (côté max 1) reçoit la clé de D, NULLable
            lien(11, 3, 8, Cardinalite::ZeroUn),
            lien(12, 4, 8, Cardinalite::ZeroN),
        ],
        heritages: vec![Heritage {
            id: 13,
            loo_id: None,
            parent_id: 5,
            enfants: vec![6],
            contrainte: ContrainteHeritage::Aucune,
            // COCHÉE : comportement historique conservé ; aucun fichier
            // original migration=1 n'est disponible pour le valider sous Wine.
            migration_rubriques: true,
            nom: String::new(),
            commentaire: String::new(),
            script_sql: String::new(),
            position: 0,
            slot1_loo: None,
            rect_loo: None,
            geometrie_loo_invalidee: false,
            slot2_csl1_loo: None,
            liens_enfants: Vec::new(),
        }],
        chaines_arc_uml_loo: Vec::new(),
        illustrations: Vec::<Illustration>::new(),
        script: String::new(),
    }
}

#[test]
fn ldd_cas_synthetiques() {
    let script = script_ldd(&doc_synthetique());

    // 1,1 : le côté (1,1) reçoit la FK, NOT NULL, et UNIQUE côté source max 1
    let b = extrait_table(&script, "B");
    assert!(b.contains("IA INT NOT NULL"), "{b}");
    assert!(
        b.contains("CONSTRAINT B_A_FK FOREIGN KEY (IA) REFERENCES A (IA)"),
        "{b}"
    );
    assert!(b.contains("CONSTRAINT B_IA_AK UNIQUE (IA)"), "{b}");
    assert!(b.contains("CONSTRAINT B_PK PRIMARY KEY (IB)"), "{b}");

    // récepteur (0,1) : FK NULLable, pas de UNIQUE (source max n)
    let c = extrait_table(&script, "C");
    assert!(c.contains("    IDD INT,"), "FK NULLable attendue\n{c}");
    assert!(
        !c.contains("IDD INT NOT NULL"),
        "FK ne doit pas être NOT NULL\n{c}"
    );
    assert!(
        c.contains("CONSTRAINT C_D_FK FOREIGN KEY (IDD) REFERENCES D (IDD)"),
        "{c}"
    );
    assert!(!c.contains("_AK"), "pas de AK attendue\n{c}");

    // héritage : PK parent en tête, clé technique retirée, pas de virgule traînante
    let e = extrait_table(&script, "E");
    assert!(e.contains("IP INT NOT NULL"), "{e}");
    assert!(
        e.contains("X VARCHAR(50) NOT NULL"),
        "case NOT NULL cochée\n{e}"
    );
    assert!(
        e.contains("CONSTRAINT E_X_AK UNIQUE (X)"),
        "case UNIQUE cochée\n{e}"
    );
    assert!(
        e.contains("    Y VARCHAR(50),"),
        "Y sans case est NULLable\n{e}"
    );
    assert!(
        !e.contains("Y VARCHAR(50) NOT NULL"),
        "Y ne doit pas être NOT NULL\n{e}"
    );
    assert!(
        !e.contains("IDE"),
        "clé technique ne doit pas subsister\n{e}"
    );
    assert!(e.contains("CONSTRAINT E_PK PRIMARY KEY (IP)"), "{e}");
    assert!(
        e.contains("CONSTRAINT E_P_FK FOREIGN KEY (IP) REFERENCES P (IP)"),
        "{e}"
    );
    assert!(!script.contains(",\r\n);"), "virgule traînante\n{script}");

    verifie_ordre_topologique(&script);
}

/// Héritage migration DÉCOCHÉE avec identifiant propre (cas Looping1.loo
/// original sous Wine) : l'enfant garde sa PK, la clé du parent est ajoutée en
/// FK avec UNIQUE si la contrainte est d'exclusion (X/XT).
#[test]
fn ldd_heritage_sans_migration() {
    let entite = |id: u32, nom: &str, pk: &str| Entite {
        id,
        nom: nom.into(),
        commentaire: String::new(),
        x: 0.0,
        y: 0.0,
        largeur: 150.0,
        hauteur_stockee: None,
        uml_loo: None,
        slot2_csl1_loo: None,
        textes_loo: None,
        rubriques: vec![Rubrique::nouveau(id * 100, pk, TypeRubrique::Entier, true)],
    };
    let doc = Document {
        sgbd: Default::default(),
        mode_sgbd_loo: None,
        couleurs: tuxloop::domain::model::default_couleurs_doc(),
        mode_mcd: 0,
        mode_uml: 0,
        blob_orig: None,
        zooms_orig: None,
        parametres_loo: None,
        arrondi_asso: [60, 60],
        hauteur_entete: 30,
        hauteur_entete_uml: 30,
        ombre_decalage: 5,
        notation: 0,
        suivant_id: 100,
        version: 51,
        grille: 10,
        entites: vec![entite(1, "P", "IP"), entite(2, "E", "IE")],
        associations: vec![],
        liens: vec![],
        heritages: vec![Heritage {
            id: 3,
            loo_id: None,
            parent_id: 1,
            enfants: vec![2],
            contrainte: ContrainteHeritage::ExclusionTotale,
            migration_rubriques: false,
            nom: String::new(),
            commentaire: String::new(),
            script_sql: String::new(),
            position: 0,
            slot1_loo: None,
            rect_loo: None,
            geometrie_loo_invalidee: false,
            slot2_csl1_loo: None,
            liens_enfants: Vec::new(),
        }],
        chaines_arc_uml_loo: Vec::new(),
        illustrations: Vec::<Illustration>::new(),
        script: String::new(),
    };
    let script = script_ldd(&doc);
    let e = extrait_table(&script, "E");
    // l'enfant garde sa PK propre, en tête ; la clé du parent suit en FK
    assert!(e.contains("IE INT NOT NULL"), "{e}");
    assert!(e.contains("IP INT NOT NULL"), "{e}");
    assert!(
        e.find("IE INT").unwrap() < e.find("IP INT").unwrap(),
        "PK propre en tête\n{e}"
    );
    assert!(e.contains("CONSTRAINT E_PK PRIMARY KEY (IE)"), "{e}");
    assert!(
        e.contains("CONSTRAINT E_P_FK FOREIGN KEY (IP) REFERENCES P (IP)"),
        "{e}"
    );
    // XT → UNIQUE sur la clé migrée
    assert!(e.contains("CONSTRAINT E_IP_AK UNIQUE (IP)"), "{e}");
    // la PK du parent n'a PAS remplacé celle de l'enfant
    assert!(!e.contains("PRIMARY KEY (IP)"), "{e}");
    verifie_ordre_topologique(&script);

    // même document avec contrainte « Aucune » : pas de UNIQUE sur la FK
    let mut doc2 = doc.clone();
    doc2.heritages[0].contrainte = ContrainteHeritage::Aucune;
    let script2 = script_ldd(&doc2);
    let e2 = extrait_table(&script2, "E");
    assert!(
        e2.contains("CONSTRAINT E_P_FK FOREIGN KEY (IP) REFERENCES P (IP)"),
        "{e2}"
    );
    assert!(!e2.contains("_AK"), "pas de UNIQUE sans exclusion\n{e2}");
}
