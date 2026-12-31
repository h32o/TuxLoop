//! Tests de régression de l'édition : multi-sélection, suppression multiple,
//! alignement, copier/coller (extraire/coller), tout sélectionner.

use tuxloop::domain::model::{
    Alignement, ArcChainLoo, ArcProprietaireLoo, ArcRecordLoo, Association, Cardinalite, Cible,
    ContrainteHeritage, Document, Entite, Formalisme, Heritage, HeritageLienProps, Illustration, Lien,
    PressePapiers, Rubrique, Selection, TypeRubrique,
};

fn entite(id: u32, nom: &str, x: f32, y: f32) -> Entite {
    Entite {
        id,
        nom: nom.into(),
        commentaire: String::new(),
        x,
        y,
        largeur: 150.0,
        hauteur_stockee: None,
        uml_loo: None,
        slot2_csl1_loo: None,
        textes_loo: None,
        rubriques: vec![Rubrique::nouveau(id * 100, "ID", TypeRubrique::Entier, true)],
    }
}

fn doc_exemple() -> Document {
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
            entite(1, "A", 0.0, 0.0),
            entite(2, "B", 300.0, 0.0),
            entite(3, "C", 0.0, 300.0),
        ],
        associations: vec![Association {
            id: 4,
            nom: "R".into(),
            commentaire: String::new(),
            x: 150.0,
            y: 100.0,
            largeur: 120.0,
            hauteur: 40.0,
            rubriques: vec![],
            marge: 10,
            flag_rendu: 0,
            slot2_csl1_loo: None,
            textes_loo: None,
        }],
        liens: vec![
            Lien { id: 5, entite_id: 1, association_id: 4, card_entite: Cardinalite::UnUn, card_asso: Cardinalite::ZeroN, points: Vec::new(), role_libelle: String::new(), role_afficher: false, identifiant_relatif: false, card_min: None, card_max: None, suffixer_cles: false, renommer_cle: false, lissage: false, layout_loo: None, chain_loo: None },
            Lien { id: 6, entite_id: 2, association_id: 4, card_entite: Cardinalite::ZeroN, card_asso: Cardinalite::ZeroN, points: Vec::new(), role_libelle: String::new(), role_afficher: false, identifiant_relatif: false, card_min: None, card_max: None, suffixer_cles: false, renommer_cle: false, lissage: false, layout_loo: None, chain_loo: None },
        ],
        heritages: vec![Heritage {
            id: 7,
            loo_id: None,
            parent_id: 1,
            enfants: vec![3],
            contrainte: ContrainteHeritage::Exclusion,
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
        illustrations: vec![Illustration::Texte {
            id: 8,
            x: 50.0,
            y: 50.0,
            texte: "note".into(),
        }],
        script: String::new(),
    }
}

#[test]
fn selection_multi_et_unaire() {
    let mut sel = Selection::default();
    assert!(sel.vide());
    assert_eq!(sel.unaire(), None);
    sel.ajouter(Cible::Entite(1));
    assert_eq!(sel.unaire(), Some(Cible::Entite(1)));
    sel.basculer(Cible::Entite(2)); // ajout
    assert_eq!(sel.len(), 2);
    assert_eq!(sel.unaire(), None);
    assert!(sel.contient(Cible::Entite(2)));
    sel.basculer(Cible::Entite(2)); // retrait
    assert_eq!(sel.len(), 1);
    assert!(!sel.contient(Cible::Entite(2)));
    sel.definir(Cible::Association(4));
    assert_eq!(sel.len(), 1);
    assert!(sel.contient(Cible::Association(4)));
    assert!(!sel.contient(Cible::Entite(1)));
}

#[test]
fn tout_selectionner() {
    let doc = doc_exemple();
    let mut sel = Selection::default();
    sel.tout_selectionner(&doc);
    assert_eq!(sel.len(), 8); // 3 entités + 1 association + 2 liens + 1 héritage + 1 illustration
    assert!(sel.contient(Cible::Illustration(8)));
}

#[test]
fn suppression_multiple_nettoie_les_dependances() {
    let mut doc = doc_exemple();
    let mut sel = Selection::default();
    sel.entites.insert(1); // parent de l'héritage + extrémité du lien 5
    sel.associations.insert(4);
    doc.supprimer(&sel);
    assert!(doc.entites.iter().all(|e| e.id != 1));
    assert!(doc.associations.is_empty());
    assert!(doc.liens.is_empty(), "les liens des objets supprimés doivent disparaître");
    assert!(doc.heritages.is_empty(), "l'héritage sans parent doit disparaître");
    // les objets non sélectionnés sont conservés
    assert_eq!(doc.entites.len(), 2);
    assert_eq!(doc.illustrations.len(), 1);
}

#[test]
fn suppression_enfant_ne_casse_pas_l_heritage() {
    let mut doc = doc_exemple();
    let mut sel = Selection::default();
    sel.entites.insert(3); // enfant de l'héritage
    doc.supprimer(&sel);
    // l'héritage ne doit plus référencer l'enfant supprimé
    assert!(doc.heritages.iter().all(|h| !h.enfants.contains(&3)));
}

#[test]
fn aligner_gauche_haut_et_centre() {
    let mut doc = doc_exemple();
    let mut sel = Selection::default();
    sel.entites.insert(1); // x=0, y=0
    sel.entites.insert(2); // x=300, y=0
    sel.entites.insert(3); // x=0, y=300

    // aligner à gauche : tout le monde sur x = 0 (le min)
    assert!(doc.aligner(&sel, Alignement::Gauche, true, true, Formalisme::Mcd));
    assert_eq!(doc.entite(2).unwrap().x, 0.0);

    // aligner en haut : tout le monde sur y = 0
    assert!(doc.aligner(&sel, Alignement::Haut, true, true, Formalisme::Mcd));
    assert_eq!(doc.entite(3).unwrap().y, 0.0);

    // moins de 2 objets positionnés : rien à faire
    let mut seul = Selection::default();
    seul.entites.insert(1);
    assert!(!doc.aligner(&seul, Alignement::Gauche, true, true, Formalisme::Mcd));

    // centrage horizontal : les centres convergent vers la moyenne
    let mut doc2 = doc_exemple();
    let mut sel2 = Selection::default();
    sel2.entites.insert(1);
    sel2.entites.insert(2);
    assert!(doc2.aligner(&sel2, Alignement::CentreX, true, true, Formalisme::Mcd));
    let e1 = doc2.entite(1).unwrap();
    let e2 = doc2.entite(2).unwrap();
    let c1 = e1.x + e1.boite(true, true).l / 2.0;
    let c2 = e2.x + e2.boite(true, true).l / 2.0;
    assert!((c1 - c2).abs() < 0.01, "centres alignés : {c1} vs {c2}");
}

#[test]
fn deplacer_illustration() {
    let mut doc = doc_exemple();
    assert!(doc.deplacer_cible(Cible::Illustration(8), 10.0, 20.0, Formalisme::Mcd));
    match &doc.illustrations[0] {
        Illustration::Texte { x, y, .. } => {
            assert_eq!(*x, 60.0);
            assert_eq!(*y, 70.0);
        }
        _ => panic!("variante inattendue"),
    }
    // un lien n'a pas de position propre
    assert!(!doc.deplacer_cible(Cible::Lien(5), 1.0, 1.0, Formalisme::Mcd));
}

#[test]
fn extraire_selection_simple() {
    let doc = doc_exemple();
    let mut sel = Selection::default();
    sel.entites.insert(1);
    sel.entites.insert(2);
    sel.associations.insert(4);
    let extrait = doc.extraire(&sel);
    assert_eq!(extrait.entites.len(), 2);
    assert_eq!(extrait.associations.len(), 1);
    // les deux liens ont leurs extrémités sélectionnées
    assert_eq!(extrait.liens.len(), 2);
    // l'héritage a son parent sélectionné mais aucun enfant : il est écarté
    assert!(extrait.heritages.is_empty());
    assert!(extrait.illustrations.is_empty());
}

#[test]
fn extraire_lien_explicite_emporte_ses_extremites() {
    let doc = doc_exemple();
    let mut sel = Selection::default();
    sel.liens.insert(5); // lien 1—R uniquement
    let extrait = doc.extraire(&sel);
    assert_eq!(extrait.entites.len(), 1);
    assert_eq!(extrait.entites[0].id, 1);
    assert_eq!(extrait.associations.len(), 1);
    assert_eq!(extrait.liens.len(), 1);
}

#[test]
fn extraire_heritage_explicite_emporte_parent_et_enfants() {
    let doc = doc_exemple();
    let mut sel = Selection::default();
    sel.heritages.insert(7);
    let extrait = doc.extraire(&sel);
    assert_eq!(extrait.entites.len(), 2); // parent 1 + enfant 3
    assert_eq!(extrait.heritages.len(), 1);
    assert_eq!(extrait.heritages[0].enfants, vec![3]);
    assert_eq!(extrait.heritages[0].contrainte, ContrainteHeritage::Exclusion);
}

#[test]
fn coller_remappage_ids_et_positions() {
    let mut doc = doc_exemple();
    let mut sel = Selection::default();
    sel.entites.insert(1);
    sel.entites.insert(2);
    sel.associations.insert(4);
    let extrait = doc.extraire(&sel);

    let collee = doc.coller(&extrait, 20.0, 20.0).expect("collage valide");
    // 3 + 2 entités, 1 + 1 association, 2 + 2 liens
    assert_eq!(doc.entites.len(), 5);
    assert_eq!(doc.associations.len(), 2);
    assert_eq!(doc.liens.len(), 4);
    // nouveaux identifiants (à partir de suivant_id = 100)
    assert!(collee.entites.iter().all(|&id| id >= 100));
    assert!(doc.entites.iter().filter(|e| e.id >= 100).count() == 2);
    // positions décalées
    let copie_a = doc.entites.iter().find(|e| e.id >= 100 && e.nom == "A").unwrap();
    assert_eq!((copie_a.x, copie_a.y), (20.0, 20.0));
    // les liens collés référencent les NOUVEAUX identifiants
    for l in doc.liens.iter().filter(|l| l.id >= 100) {
        assert!(collee.entites.contains(&l.entite_id) || doc.entites.iter().any(|e| e.id == l.entite_id && e.id >= 100));
        assert!(doc.associations.iter().any(|a| a.id == l.association_id && a.id >= 100));
    }
    // la sélection retournée porte sur les objets collés
    assert_eq!(collee.len(), 5); // 2 entités + 1 association + 2 liens
}

#[test]
fn coller_remappage_des_proprietaires_des_chaines_d_heritage() {
    let mut doc = doc_exemple();
    doc.heritages[0].liens_enfants = vec![1, 3].into_iter().map(|eid| {
        HeritageLienProps {
            entite_id: eid,
            chain_loo: Some(ArcChainLoo {
                version: 51,
                records: vec![ArcRecordLoo {
                    id: 1000 + eid as i32,
                    classe: "CDrawArcHeritage".into(),
                    corps: vec![0; 170],
                    block: [0, 0, 0, 0, 0, 999],
                    proprietaire: ArcProprietaireLoo::Entite(eid),
                    sommet: None,
                    arc_point: None,
                    arc_extra: None,
                }],
                geometrie_invalidee: false,
            }),
            ..Default::default()
        }
    }).collect();
    let mut sel = Selection::default();
    sel.heritages.insert(7);
    let extrait = doc.extraire(&sel);

    let collee = doc.coller(&extrait, 0.0, 0.0).expect("collage des héritages");
    let heritage = doc.heritages.iter().find(|h| collee.heritages.contains(&h.id)).unwrap();
    assert_eq!(heritage.liens_enfants.len(), 2);
    for props in &heritage.liens_enfants {
        assert!(collee.entites.contains(&props.entite_id));
        let chain = props.chain_loo.as_ref().unwrap();
        for rec in &chain.records {
            let ArcProprietaireLoo::Entite(eid) = rec.proprietaire else {
                panic!("propriétaire inattendu");
            };
            assert!(collee.entites.contains(&eid));
        }
    }
}

#[test]
fn presse_papiers_aller_retour() {
    let doc = doc_exemple();
    let mut sel = Selection::default();
    sel.tout_selectionner(&doc);
    let extrait = doc.extraire(&sel);
    let texte = serde_json::to_string(&PressePapiers::nouveau(extrait)).unwrap();
    let pp = PressePapiers::depuis_texte(&texte).expect("décodage");
    assert_eq!(pp.document.entites.len(), 3);
    assert_eq!(pp.document.heritages.len(), 1);
    assert!(texte.contains("\"format\":\"tuxloop-presse-papiers\""));
    let ancien_format = texte.replace("tuxloop-presse-papiers", "looping-presse-papiers");
    assert!(PressePapiers::depuis_texte(&ancien_format).is_some());
    // un texte quelconque n'est pas un extrait Tuxloop
    assert!(PressePapiers::depuis_texte("bonjour").is_none());
    assert!(PressePapiers::depuis_texte("{\"format\":\"autre\"}").is_none());
}

#[test]
fn inverser_selection_complemente() {
    let doc = doc_exemple();
    let mut sel = Selection::default();
    // sélectionne la 1re entité du document d'exemple
    let première = doc.entites[0].id;
    sel.ajouter(Cible::Entite(première));
    let nb_total = doc.entites.len() + doc.associations.len() + doc.liens.len()
        + doc.heritages.len() + doc.illustrations.len();

    sel.inverser(&doc);
    assert!(!sel.contient(Cible::Entite(première)), "l'objet sélectionné ne doit plus l'être");
    assert_eq!(sel.len(), nb_total - 1, "tous les autres objets doivent être sélectionnés");

    // double inversion = identité
    sel.inverser(&doc);
    assert_eq!(sel.len(), 1);
    assert!(sel.contient(Cible::Entite(première)));
}

#[test]
fn ordre_z_deplace_dans_le_vecteur() {
    use tuxloop::domain::model::{Document, OrdreZ};
    let mut doc = Document::neuf();
    // trois illustrations pour avoir un ordre à modifier
    for k in 0..3 {
        let id = doc.next_id();
        doc.illustrations.push(tuxloop::domain::model::Illustration::Ligne {
            id,
            points: vec![[k as f32 * 10.0, 0.0], [k as f32 * 10.0 + 5.0, 5.0]],
            textes_attaches: Vec::new(),
        });
    }
    let ids: Vec<u32> = doc.illustrations.iter().map(|i| i.id()).collect();
    assert_eq!(ids.len(), 3);
    let (id0, id1, id2) = (ids[0], ids[1], ids[2]);

    // premier plan : l'objet 0 passe à la fin
    let mut sel = Selection::default();
    sel.illustrations.insert(id0);
    assert!(doc.ordre_z(&sel, OrdreZ::Premier));
    let ordre: Vec<u32> = doc.illustrations.iter().map(|i| i.id()).collect();
    assert_eq!(ordre, vec![id1, id2, id0], "premier plan = fin du vecteur");

    // dernier plan : retour au début
    assert!(doc.ordre_z(&sel, OrdreZ::Dernier));
    let ordre: Vec<u32> = doc.illustrations.iter().map(|i| i.id()).collect();
    assert_eq!(ordre, vec![id0, id1, id2], "dernier plan = début du vecteur");

    // devant : échange avec le successeur
    assert!(doc.ordre_z(&sel, OrdreZ::Devant));
    let ordre: Vec<u32> = doc.illustrations.iter().map(|i| i.id()).collect();
    assert_eq!(ordre, vec![id1, id0, id2], "devant = un cran vers la fin");

    // derrière : retour
    assert!(doc.ordre_z(&sel, OrdreZ::Derriere));
    let ordre: Vec<u32> = doc.illustrations.iter().map(|i| i.id()).collect();
    assert_eq!(ordre, vec![id0, id1, id2], "derrière = un cran vers le début");

    // sans sélection : aucun changement
    let vide = Selection::default();
    assert!(!doc.ordre_z(&vide, OrdreZ::Premier));
}

#[test]
fn redimensionnement_cible_largeur_et_plancher() {
    let mut doc = doc_exemple();

    // plancher de largeur : entité >= 82 (contenu) ; autres cibles → None
    // (les associations sont auto-dimensionnées dans l'original)
    let min_e = doc.largeur_min_cible(Cible::Entite(1), true).expect("plancher entité");
    assert!(min_e >= 82.0, "plancher entité >= 82 : {min_e}");
    assert_eq!(doc.largeur_min_cible(Cible::Association(4), true), None);
    assert_eq!(doc.largeur_min_cible(Cible::Lien(5), true), None);

    // redimensionnement bord droit : x inchangé, largeur posée
    assert!(doc.redimensionner_cible(Cible::Entite(1), 0.0, 220.0));
    let e = doc.entite(1).unwrap();
    assert_eq!(e.x, 0.0);
    assert_eq!(e.largeur, 220.0);
    assert_eq!(e.boite(true, true).l, 220.0, "la boîte suit la largeur stockée");

    // même valeur → pas de changement
    assert!(!doc.redimensionner_cible(Cible::Entite(1), 0.0, 220.0));

    // bord gauche : le bord droit reste fixe (x + largeur constant)
    let droit_avant = doc.entite(1).unwrap().x + doc.entite(1).unwrap().largeur;
    assert!(doc.redimensionner_cible(Cible::Entite(1), 40.0, droit_avant - 40.0));
    let e = doc.entite(1).unwrap();
    assert_eq!(e.x, 40.0);
    assert_eq!(e.x + e.largeur, droit_avant, "bord droit fixe");

    // cibles non redimensionnables → false
    assert!(!doc.redimensionner_cible(Cible::Association(4), 150.0, 200.0));
    assert!(!doc.redimensionner_cible(Cible::Lien(5), 0.0, 300.0));

    // aller-retour .loo : la largeur redimensionnée est persistée (rect)
    let (octets, _) = tuxloop::infra::loo_write::serialize(&doc);
    let res = tuxloop::infra::loo::parse(&octets).expect("re-parse");
    let e2 = res.document.entite(1).unwrap();
    assert_eq!(e2.x, 40.0, "x persisté");
    assert_eq!(e2.largeur, droit_avant - 40.0, "largeur persistée dans le rect");
}

#[test]
fn courbe_lisse_passe_par_tous_les_sommets() {
    use tuxloop::domain::model::courbe_lisse;

    // moins de 3 points : segment droit, points renvoyés tels quels
    assert_eq!(courbe_lisse(&[], 16), Vec::<[f32; 2]>::new());
    assert_eq!(courbe_lisse(&[[1.0, 2.0]], 16), vec![[1.0, 2.0]]);
    assert_eq!(
        courbe_lisse(&[[0.0, 0.0], [10.0, 10.0]], 16),
        vec![[0.0, 0.0], [10.0, 10.0]],
        "2 points : segment droit inchangé"
    );
    assert_eq!(
        courbe_lisse(&[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]], 0),
        vec![[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]],
        "subdivisions = 0 : points inchangés"
    );

    // 4 sommets : la courbe passe par chacun d'eux et aux extrémités exactes
    let sommets = [[0.0, 0.0], [100.0, 50.0], [200.0, -40.0], [300.0, 30.0]];
    let lisse = courbe_lisse(&sommets, 16);
    assert_eq!(lisse.len(), (4 - 1) * 16 + 1, "1 + (n-1)×subdivisions points");
    assert_eq!(lisse[0], [0.0, 0.0], "premier point exact");
    assert_eq!(lisse[lisse.len() - 1], [300.0, 30.0], "dernier point exact");
    for (i, s) in sommets.iter().enumerate() {
        let attendu = lisse[i * 16];
        assert!(
            (attendu[0] - s[0]).abs() < 1e-3 && (attendu[1] - s[1]).abs() < 1e-3,
            "sommet {i} {s:?} traversé, obtenu {attendu:?}"
        );
    }
    // aucun point NaN, et la courbe reste dans l'enveloppe des sommets (Catmull-Rom)
    assert!(lisse.iter().all(|p| p[0].is_finite() && p[1].is_finite()));
    for p in &lisse {
        assert!(p[0] >= -60.0 && p[0] <= 360.0, "débordement x : {p:?}");
        assert!(p[1] >= -80.0 && p[1] <= 90.0, "débordement y : {p:?}");
    }
}
