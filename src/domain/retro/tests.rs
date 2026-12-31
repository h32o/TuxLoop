//! Tests de rétroconception SQL.
//! Extrait de domain/retro.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::{Cardinalite, TypeRubrique};
use super::parser::type_depuis_sql;

    use super::*;

    #[test]
    fn parse_create_table_simple() {
        let sql = r#"
CREATE TABLE TUTEUR (
    IDTUTEUR INT NOT NULL,
    NOM VARCHAR(50) NOT NULL,
    EMAIL VARCHAR(100),
    CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR)
);
"#;
        let tables = parse_sql(sql);
        assert_eq!(tables.len(), 1);
        let t = &tables[0];
        assert_eq!(t.nom, "TUTEUR");
        assert_eq!(t.cols.len(), 3);
        assert_eq!(t.cols[0].nom, "IDTUTEUR");
        assert!(t.cols[0].not_null);
        assert_eq!(t.cols[1].nom, "NOM");
        assert_eq!(t.cols[1].taille, Some(50));
        assert!(!t.cols[2].not_null);
        assert_eq!(t.pk, vec!["IDTUTEUR"]);
    }

    #[test]
    fn parse_foreign_key() {
        let sql = r#"
CREATE TABLE ENSEIGNANT (
    DEPARTEMENT VARCHAR(50) NOT NULL,
    IDTUTEUR INT NOT NULL,
    CONSTRAINT ENSEIGNANT_PK PRIMARY KEY (DEPARTEMENT),
    CONSTRAINT ENSEIGNANT_TUTEUR_FK FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)
);
"#;
        let tables = parse_sql(sql);
        assert_eq!(tables.len(), 1);
        let t = &tables[0];
        assert_eq!(t.fks.len(), 1);
        assert_eq!(t.fks[0].cols, vec!["IDTUTEUR"]);
        assert_eq!(t.fks[0].table_ref, "TUTEUR");
        assert_eq!(t.fks[0].cols_ref, vec!["IDTUTEUR"]);
    }

    #[test]
    fn construire_document_cree_entites_et_associations() {
        let sql = r#"
CREATE TABLE TUTEUR (
    IDTUTEUR INT NOT NULL,
    NOM VARCHAR(50) NOT NULL,
    CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR)
);
CREATE TABLE ENSEIGNANT (
    DEPARTEMENT VARCHAR(50) NOT NULL,
    IDTUTEUR INT NOT NULL,
    CONSTRAINT ENSEIGNANT_PK PRIMARY KEY (DEPARTEMENT),
    CONSTRAINT ENSEIGNANT_TUTEUR_FK FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)
);
"#;
        let doc = retroconcevoir(sql);
        assert_eq!(doc.entites.len(), 2);
        assert_eq!(doc.associations.len(), 1);
        assert_eq!(doc.liens.len(), 2);

        // Vérifie les noms
        let noms: Vec<&str> = doc.entites.iter().map(|e| e.nom.as_str()).collect();
        assert!(noms.contains(&"TUTEUR"));
        assert!(noms.contains(&"ENSEIGNANT"));

        // Vérifie que IDTUTEUR est identifiant dans TUTEUR
        let tuteur = doc.entites.iter().find(|e| e.nom == "TUTEUR").unwrap();
        let idtuteur = tuteur.rubriques.iter().find(|r| r.nom == "IDTUTEUR").unwrap();
        assert!(idtuteur.identifiant);

        // Vérifie les cardinalités : FK NOT NULL → 1,n côté source
        let lien_source = doc.liens.iter()
            .find(|l| {
                let e = doc.entite(l.entite_id).unwrap();
                e.nom == "ENSEIGNANT"
            })
            .unwrap();
        assert_eq!(lien_source.card_entite, Cardinalite::UnN);
    }

    #[test]
    fn type_depuis_sql_mapping() {
        assert_eq!(type_depuis_sql("INT"), (TypeRubrique::Entier, None));
        assert_eq!(type_depuis_sql("VARCHAR(50)"), (TypeRubrique::TexteAsciiVariable, Some(50)));
        assert_eq!(type_depuis_sql("CHAR(2)"), (TypeRubrique::TexteAsciiFixe, Some(2)));
        assert_eq!(type_depuis_sql("DATE"), (TypeRubrique::Date, None));
        assert_eq!(type_depuis_sql("DATETIME"), (TypeRubrique::DateHeure, None));
        assert_eq!(type_depuis_sql("DECIMAL(10)"), (TypeRubrique::Decimal, Some(10)));
        assert_eq!(type_depuis_sql("BIT"), (TypeRubrique::Booleen, None));
    }

    #[test]
    fn fk_cols_excluses_des_rubriques() {
        // Les colonnes FK ne doivent PAS apparaître comme rubriques de l'entité
        // (elles sont représentées par l'association dans le MCD)
        let sql = r#"
CREATE TABLE TUTEUR (
    IDTUTEUR INT NOT NULL,
    NOM VARCHAR(50) NOT NULL,
    CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR)
);
CREATE TABLE ENSEIGNANT (
    DEPARTEMENT VARCHAR(50) NOT NULL,
    IDTUTEUR INT NOT NULL,
    NOM VARCHAR(50),
    CONSTRAINT ENSEIGNANT_PK PRIMARY KEY (DEPARTEMENT),
    CONSTRAINT ENSEIGNANT_TUTEUR_FK FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)
);
"#;
        let doc = retroconcevoir(sql);
        let enseignant = doc.entites.iter().find(|e| e.nom == "ENSEIGNANT").unwrap();
        // IDTUTEUR est une FK et ne fait pas partie de la PK → exclue des rubriques
        assert!(!enseignant.rubriques.iter().any(|r| r.nom == "IDTUTEUR"),
            "IDTUTEUR (FK) ne doit pas être une rubrique");
        // DEPARTEMENT (PK) et NOM restent
        assert!(enseignant.rubriques.iter().any(|r| r.nom == "DEPARTEMENT"));
        assert!(enseignant.rubriques.iter().any(|r| r.nom == "NOM"));
    }

    #[test]
    fn fk_dans_pk_restee_comme_identifiant() {
        // Si la FK fait partie de la PK (identifiant relatif), elle reste
        let sql = r#"
CREATE TABLE TUTEUR (
    IDTUTEUR INT NOT NULL,
    CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR)
);
CREATE TABLE ENSEIGNANT (
    IDTUTEUR INT NOT NULL,
    DEPARTEMENT VARCHAR(50) NOT NULL,
    CONSTRAINT ENSEIGNANT_PK PRIMARY KEY (IDTUTEUR, DEPARTEMENT),
    CONSTRAINT ENSEIGNANT_TUTEUR_FK FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)
);
"#;
        let doc = retroconcevoir(sql);
        let enseignant = doc.entites.iter().find(|e| e.nom == "ENSEIGNANT").unwrap();
        // IDTUTEUR est FK ET PK → conservée comme identifiant
        let idtuteur = enseignant.rubriques.iter().find(|r| r.nom == "IDTUTEUR");
        assert!(idtuteur.is_some(), "IDTUTEUR (FK+PK) doit rester");
        assert!(idtuteur.unwrap().identifiant);
    }

    #[test]
    fn alter_table_add_constraint() {
        let sql = r#"
CREATE TABLE TUTEUR (
    IDTUTEUR INT NOT NULL,
    NOM VARCHAR(50)
);
CREATE TABLE ENSEIGNANT (
    DEPARTEMENT VARCHAR(50) NOT NULL,
    IDTUTEUR INT NOT NULL
);
ALTER TABLE TUTEUR ADD CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR);
ALTER TABLE ENSEIGNANT ADD CONSTRAINT ENSEIGNANT_PK PRIMARY KEY (DEPARTEMENT);
ALTER TABLE ENSEIGNANT ADD CONSTRAINT ENSEIGNANT_FK FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR);
"#;
        let tables = parse_sql(sql);
        assert_eq!(tables.len(), 2);
        let tuteur = tables.iter().find(|t| t.nom == "TUTEUR").unwrap();
        assert_eq!(tuteur.pk, vec!["IDTUTEUR"]);
        let enseignant = tables.iter().find(|t| t.nom == "ENSEIGNANT").unwrap();
        assert_eq!(enseignant.pk, vec!["DEPARTEMENT"]);
        assert_eq!(enseignant.fks.len(), 1);
        assert_eq!(enseignant.fks[0].table_ref, "TUTEUR");
    }

    #[test]
    fn schema_qualifier_supprime() {
        let sql = r#"
CREATE TABLE dbo.TUTEUR (
    IDTUTEUR INT NOT NULL,
    CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR)
);
CREATE TABLE public.ENSEIGNANT (
    DEPARTEMENT VARCHAR(50) NOT NULL,
    IDTUTEUR INT NOT NULL,
    CONSTRAINT ENSEIGNANT_PK PRIMARY KEY (DEPARTEMENT),
    CONSTRAINT ENSEIGNANT_FK FOREIGN KEY (IDTUTEUR) REFERENCES dbo.TUTEUR (IDTUTEUR)
);
"#;
        let tables = parse_sql(sql);
        assert_eq!(tables.len(), 2);
        assert_eq!(tables[0].nom, "TUTEUR");
        assert_eq!(tables[1].nom, "ENSEIGNANT");
        assert_eq!(tables[1].fks[0].table_ref, "TUTEUR");
    }

    #[test]
    fn associations_dedupliquees() {
        // Deux FKs entre les mêmes tables → une seule association
        let sql = r#"
CREATE TABLE A (
    IDA INT NOT NULL,
    CONSTRAINT A_PK PRIMARY KEY (IDA)
);
CREATE TABLE B (
    IDB INT NOT NULL,
    IDA1 INT,
    IDA2 INT,
    CONSTRAINT B_PK PRIMARY KEY (IDB),
    CONSTRAINT B_A1_FK FOREIGN KEY (IDA1) REFERENCES A (IDA),
    CONSTRAINT B_A2_FK FOREIGN KEY (IDA2) REFERENCES A (IDA)
);
"#;
        let doc = retroconcevoir(sql);
        assert_eq!(doc.associations.len(), 1, "Une seule association entre A et B");
        // 2 liens : A→asso et B→asso (pas de doublon)
        assert_eq!(doc.liens.len(), 2);
    }

    #[test]
    fn table_jonction_devient_association_porteuse() {
        // Table de jonction avec attribut propre → association porteuse
        let sql = r#"
CREATE TABLE ETUDIANT (
    INE VARCHAR(11) NOT NULL,
    NOM VARCHAR(50),
    CONSTRAINT ETUDIANT_PK PRIMARY KEY (INE)
);
CREATE TABLE STAGE (
    IDSTAGE INT NOT NULL,
    SUJET VARCHAR(200),
    CONSTRAINT STAGE_PK PRIMARY KEY (IDSTAGE)
);
CREATE TABLE PASSER (
    INE VARCHAR(11) NOT NULL,
    IDSTAGE INT NOT NULL,
    DATE_OBTENTION DATE,
    NOTE DECIMAL(4),
    CONSTRAINT PASSER_PK PRIMARY KEY (INE, IDSTAGE),
    CONSTRAINT PASSER_ETUDIANT_FK FOREIGN KEY (INE) REFERENCES ETUDIANT (INE),
    CONSTRAINT PASSER_STAGE_FK FOREIGN KEY (IDSTAGE) REFERENCES STAGE (IDSTAGE)
);
"#;
        let doc = retroconcevoir(sql);
        // PASSER est une table de jonction → pas une entité, mais une association
        assert_eq!(doc.entites.len(), 2, "ETUDIANT et STAGE seulement");
        assert!(!doc.entites.iter().any(|e| e.nom == "PASSER"),
            "PASSER ne doit pas être une entité");
        assert_eq!(doc.associations.len(), 1, "Une association pour PASSER");
        let asso = &doc.associations[0];
        // L'association porte les colonnes non-FK de PASSER
        assert!(asso.rubriques.iter().any(|r| r.nom == "DATE_OBTENTION"),
            "DATE_OBTENTION doit être une rubrique de l'association");
        assert!(asso.rubriques.iter().any(|r| r.nom == "NOTE"),
            "NOTE doit être une rubrique de l'association");
        // INE et IDSTAGE (FKs) ne sont PAS des rubriques
        assert!(!asso.rubriques.iter().any(|r| r.nom == "INE"));
        assert!(!asso.rubriques.iter().any(|r| r.nom == "IDSTAGE"));
        // 2 liens : ETUDIANT→asso et STAGE→asso
        assert_eq!(doc.liens.len(), 2);
    }

    #[test]
    fn nom_association_depuis_contrainte() {
        // Le nom de la contrainte FK est utilisé pour nommer l'association
        let sql = r#"
CREATE TABLE TUTEUR (
    IDTUTEUR INT NOT NULL,
    CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR)
);
CREATE TABLE ENSEIGNANT (
    DEPARTEMENT VARCHAR(50) NOT NULL,
    IDTUTEUR INT NOT NULL,
    CONSTRAINT ENSEIGNANT_PK PRIMARY KEY (DEPARTEMENT),
    CONSTRAINT ENSEIGNANT_TUTEUR_FK FOREIGN KEY (IDTUTEUR) REFERENCES TUTEUR (IDTUTEUR)
);
"#;
        let doc = retroconcevoir(sql);
        assert_eq!(doc.associations.len(), 1);
        assert_eq!(doc.associations[0].nom, "ENSEIGNANT_TUTEUR_FK",
            "Le nom de la contrainte doit être utilisé");
    }

    #[test]
    fn layout_par_forces_positions_negatives() {
        // Le layout doit produire des positions positives (recentrées)
        let sql = r#"
CREATE TABLE A (IDA INT NOT NULL, CONSTRAINT A_PK PRIMARY KEY (IDA));
CREATE TABLE B (IDB INT NOT NULL, IDA INT, CONSTRAINT B_PK PRIMARY KEY (IDB),
    CONSTRAINT B_A_FK FOREIGN KEY (IDA) REFERENCES A (IDA));
CREATE TABLE C (IDC INT NOT NULL, IDA INT, CONSTRAINT C_PK PRIMARY KEY (IDC),
    CONSTRAINT C_A_FK FOREIGN KEY (IDA) REFERENCES A (IDA));
"#;
        let doc = retroconcevoir(sql);
        for e in &doc.entites {
            assert!(e.x >= 0.0, "x doit être positif : {}", e.x);
            assert!(e.y >= 0.0, "y doit être positif : {}", e.y);
        }
        for a in &doc.associations {
            assert!(a.x >= 0.0, "asso x doit être positif : {}", a.x);
            assert!(a.y >= 0.0, "asso y doit être positif : {}", a.y);
        }
    }

    #[test]
    fn self_referencing_fk() {
        // FK qui référence la même table (ex: employé → manager)
        let sql = r#"
CREATE TABLE EMPLOYE (
    IDEMP INT NOT NULL,
    NOM VARCHAR(50),
    IDMANAGER INT,
    CONSTRAINT EMPLOYE_PK PRIMARY KEY (IDEMP),
    CONSTRAINT EMPLOYE_MANAGER_FK FOREIGN KEY (IDMANAGER) REFERENCES EMPLOYE (IDEMP)
);
"#;
        let doc = retroconcevoir(sql);
        assert_eq!(doc.entites.len(), 1);
        assert_eq!(doc.associations.len(), 1, "Association réflexive");
        // 2 liens : les deux extrémités pointent vers la même entité
        assert_eq!(doc.liens.len(), 2);
        let emp_id = doc.entites[0].id;
        assert!(doc.liens.iter().all(|l| l.entite_id == emp_id));
    }

    #[test]
    fn script_source_est_conserve_dans_le_document() {
        let sql = "-- complément conservé\r\nCREATE TABLE TUTEUR (\r\n    IDTUTEUR INT NOT NULL,\r\n    CONSTRAINT TUTEUR_PK PRIMARY KEY (IDTUTEUR)\r\n);\r\n";
        let doc = retroconcevoir(sql);
        assert_eq!(doc.script, sql);

        let (octets, _) = crate::infra::loo_write::serialize(&doc);
        let relu = crate::infra::loo::parse(&octets).expect("re-parse rétroconception").document;
        assert_eq!(relu.script, sql);
    }
