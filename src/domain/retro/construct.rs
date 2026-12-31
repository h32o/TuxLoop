//! Construction du document MCD à partir des tables SQL analysées.
//! Extrait de domain/retro.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::{Association, Cardinalite, Document, Entite, Lien, Rubrique};
use super::parser::{TableSql, type_depuis_sql};
use super::layout::layout_par_forces;

/// Construit un Document MCD à partir des tables SQL parsées.
///
/// Règles de reconstruction :
/// - Chaque table → une entité (rubriques = colonnes HORS clés étrangères).
/// - Détection des tables de jonction (2+ FKs formant la PK) → association
///   porteuse avec les colonnes non-FK comme rubriques de l'association.
/// - FKs multiples entre les mêmes tables → une seule association.
/// - Noms d'associations depuis les contraintes FK quand disponibles.
/// - Layout par forces (repulsion + attraction le long des liens).
pub fn construire_document(tables: &[TableSql]) -> Document {
    let mut doc = Document::neuf();
    let mut table_vers_entite: std::collections::HashMap<String, u32> =
        std::collections::HashMap::new();

    // --- Détection des tables de jonction ---
    // Une table de jonction a 2+ FKs et sa PK est composée principalement de FKs.
    // Les colonnes non-FK et non-PK deviennent des rubriques de l'association.
    let est_jonction: std::collections::HashMap<String, bool> = tables
        .iter()
        .map(|t| {
            let nb_fks = t.fks.len();
            if nb_fks < 2 {
                return (t.nom.to_uppercase(), false);
            }
            // Compte combien de colonnes PK sont aussi des FKs
            let fk_cols: std::collections::HashSet<&str> = t.fks
                .iter()
                .flat_map(|fk| fk.cols.iter().map(|s| s.as_str()))
                .collect();
            let pk_fk = t.pk.iter().filter(|c| fk_cols.contains(c.as_str())).count();
            // Jonction si la plupart de la PK est composée de FKs
            let est_jonction = !t.pk.is_empty() && pk_fk >= t.pk.len() / 2 + t.pk.len() % 2;
            (t.nom.to_uppercase(), est_jonction)
        })
        .collect();

    // Pré-calcule l'ensemble des colonnes FK par table
    let fk_cols_de: std::collections::HashMap<String, std::collections::HashSet<String>> = tables
        .iter()
        .map(|t| {
            let cols: std::collections::HashSet<String> = t
                .fks
                .iter()
                .flat_map(|fk| fk.cols.iter().cloned())
                .collect();
            (t.nom.to_uppercase(), cols)
        })
        .collect();

    // Passe 1 : créer les entités (SAUF les tables de jonction)
    for table in tables {
        if est_jonction.get(&table.nom.to_uppercase()).copied().unwrap_or(false) {
            continue; // Table de jonction → sera une association, pas une entité
        }
        let entite_id = doc.next_id();
        let fk_cols = fk_cols_de.get(&table.nom.to_uppercase());
        let mut rubriques = Vec::new();
        for col in &table.cols {
            let est_fk = fk_cols.map(|s| s.contains(&col.nom)).unwrap_or(false);
            let est_pk = table.pk.contains(&col.nom);
            if est_fk && !est_pk {
                continue;
            }
            let rid = doc.next_id();
            let (type_r, taille) = type_depuis_sql(&col.type_sql);
            let mut r = Rubrique::nouveau(rid, &col.nom, type_r, est_pk);
            r.taille = taille;
            r.not_null = col.not_null || est_pk;
            r.unique = table.uniques.iter().any(|u| u.len() == 1 && u[0] == col.nom);
            rubriques.push(r);
        }
        doc.entites.push(Entite {
            id: entite_id,
            nom: table.nom.clone(),
            commentaire: String::new(),
            x: 0.0,
            y: 0.0,
            largeur: 150.0,
            hauteur_stockee: None,
            uml_loo: None,
            slot2_csl1_loo: None,
            textes_loo: None,
            rubriques,
        });
        table_vers_entite.insert(table.nom.to_uppercase(), entite_id);
    }

    // Passe 2 : créer les associations depuis les FKs et tables de jonction.
    // Structure pour regrouper les FKs par paire de tables.
    struct AssoBuilder {
        nom: String,
        entite_ids: Vec<u32>,
        cards: Vec<(u32, Cardinalite)>, // (entite_id, cardinalité côté entité)
        rubriques: Vec<Rubrique>,
    }
    let mut builders: Vec<AssoBuilder> = Vec::new();
    let mut cle_vers_builder: std::collections::HashMap<(String, String), usize> =
        std::collections::HashMap::new();

    // 2a. Tables de jonction → association porteuse
    for table in tables {
        if !est_jonction.get(&table.nom.to_uppercase()).copied().unwrap_or(false) {
            continue;
        }
        // Collecte les entités référencées par les FKs de la jonction
        let mut entite_ids = Vec::new();
        let mut cards = Vec::new();
        let mut nom_parties = Vec::new();
        for fk in &table.fks {
            if let Some(&ref_id) = table_vers_entite.get(&fk.table_ref.to_uppercase()) {
                if !entite_ids.contains(&ref_id) {
                    entite_ids.push(ref_id);
                    nom_parties.push(fk.table_ref.clone());
                    // Côté référence : 1,1 si FK dans PK, sinon 0,1
                    let fk_dans_pk = fk.cols.iter().all(|c| table.pk.contains(c));
                    cards.push((ref_id, if fk_dans_pk { Cardinalite::UnUn } else { Cardinalite::ZeroUn }));
                }
            }
        }
        if entite_ids.len() < 2 {
            continue;
        }
        // Rubriques de l'association : colonnes non-FK de la table de jonction
        let fk_cols = fk_cols_de.get(&table.nom.to_uppercase());
        let mut rubriques = Vec::new();
        for col in &table.cols {
            let est_fk = fk_cols.map(|s| s.contains(&col.nom)).unwrap_or(false);
            if est_fk {
                continue;
            }
            let rid = doc.next_id();
            let (type_r, taille) = type_depuis_sql(&col.type_sql);
            let mut r = Rubrique::nouveau(rid, &col.nom, type_r, false);
            r.taille = taille;
            r.not_null = col.not_null;
            rubriques.push(r);
        }
        // Nom : contrainte de la première FK ou concaténation des tables
        let nom = table.fks.first()
            .and_then(|fk| fk.nom_contrainte.clone())
            .unwrap_or_else(|| nom_parties.join("_"));
        builders.push(AssoBuilder {
            nom,
            entite_ids,
            cards,
            rubriques,
        });
    }

    // 2b. FKs classiques → associations binaires (avec déduplication)
    for table in tables {
        if est_jonction.get(&table.nom.to_uppercase()).copied().unwrap_or(false) {
            continue; // Déjà traité comme jonction
        }
        let Some(&source_id) = table_vers_entite.get(&table.nom.to_uppercase()) else {
            continue;
        };
        for fk in &table.fks {
            let Some(&ref_id) = table_vers_entite.get(&fk.table_ref.to_uppercase()) else {
                continue;
            };
            // Clé de déduplication : paire triée
            let mut paire = [table.nom.to_uppercase(), fk.table_ref.to_uppercase()];
            paire.sort();
            let cle = (paire[0].clone(), paire[1].clone());

            // Cardinalités
            let fk_not_null = fk.cols.iter().any(|c| {
                table.cols.iter().any(|col| &col.nom == c && col.not_null)
            });
            let card_source = if fk_not_null { Cardinalite::UnN } else { Cardinalite::ZeroN };
            let fk_dans_pk = fk.cols.iter().all(|c| table.pk.contains(c));
            let fk_unique = table.uniques.iter().any(|u| {
                u.len() == fk.cols.len() && fk.cols.iter().all(|c| u.contains(c))
            });
            let card_ref = if fk_dans_pk {
                Cardinalite::UnUn
            } else if fk_unique {
                Cardinalite::ZeroUn
            } else {
                Cardinalite::ZeroUn
            };

            if let Some(&bidx) = cle_vers_builder.get(&cle) {
                // Association existante : ajoute les cardinalités si pas déjà présentes
                let b = &mut builders[bidx];
                if !b.cards.iter().any(|(id, _)| *id == source_id) {
                    b.cards.push((source_id, card_source));
                    if !b.entite_ids.contains(&source_id) {
                        b.entite_ids.push(source_id);
                    }
                }
                if !b.cards.iter().any(|(id, _)| *id == ref_id) {
                    b.cards.push((ref_id, card_ref));
                    if !b.entite_ids.contains(&ref_id) {
                        b.entite_ids.push(ref_id);
                    }
                }
            } else {
                // Nouvelle association
                let nom = fk.nom_contrainte.clone()
                    .unwrap_or_else(|| format!("{}_{}", table.nom, fk.table_ref));
                let bidx = builders.len();
                builders.push(AssoBuilder {
                    nom,
                    entite_ids: vec![source_id, ref_id],
                    cards: vec![(source_id, card_source), (ref_id, card_ref)],
                    rubriques: Vec::new(),
                });
                cle_vers_builder.insert(cle, bidx);
            }
        }
    }

    // Passe 3 : matérialise les associations et les liens
    for builder in &builders {
        let asso_id = doc.next_id();
        doc.associations.push(Association {
            id: asso_id,
            nom: builder.nom.clone(),
            commentaire: String::new(),
            x: 0.0,
            y: 0.0,
            largeur: 120.0,
            hauteur: 40.0,
            rubriques: builder.rubriques.clone(),
            marge: 10,
            flag_rendu: 0,
            slot2_csl1_loo: None,
            textes_loo: None,
        });
        for &entite_id in &builder.entite_ids {
            let card = builder.cards.iter()
                .find(|(id, _)| *id == entite_id)
                .map(|(_, c)| *c)
                .unwrap_or(Cardinalite::ZeroN);
            let lien_id = doc.next_id();
            doc.liens.push(Lien {
                id: lien_id,
                entite_id,
                association_id: asso_id,
                card_entite: card,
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
            });
        }
    }

    // Passe 4 : layout par forces (Fruchterman-Reingold simplifié)
    layout_par_forces(&mut doc);

    doc
}
