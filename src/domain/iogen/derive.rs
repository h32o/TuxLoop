//! Dérivation relationnelle du MCD vers des tables MLD et tri topologique.
//! Extrait de domain/iogen.rs le 2026-12-27 (refactoring SOLID).

use super::sql::{
    calculer_courts, max_n, min_un, normalise, parametres_custom_fresh,
    type_entier_with_warnings, type_sql_with_warnings,
};
use crate::domain::model::{
    Association, ContrainteHeritage, Document, Lien, ParametresLoo, Rubrique,
};
use std::collections::BTreeMap;

/// Une colonne de table MLD.
#[derive(Clone, Debug)]
pub(crate) struct Colonne {
    pub(crate) nom: String,
    pub(crate) sql: String,
    /// true = NULLable (FK côté récepteur optionnel, rubrique sans case NOT NULL)
    pub(crate) nullable: bool,
    /// true = colonne migrée (clé étrangère) — préfixe '#' dans le MLD textuel
    pub(crate) etrangere: bool,
    /// true = case « UNIQUE » de la rubrique (champ 23 de l'élément .loo)
    pub(crate) unique: bool,
}

/// Une contrainte FK : colonnes locales → table/colonnes référencées.
#[derive(Clone, Debug)]
pub(crate) struct CleEtrangere {
    pub(crate) nom: String,
    pub(crate) cols: Vec<String>,
    pub(crate) table_ref: String,
    pub(crate) cols_ref: Vec<String>,
}

/// Une clé alternative (UNIQUE).
#[derive(Clone, Debug)]
pub(crate) struct CleAlternee {
    pub(crate) nom: String,
    pub(crate) cols: Vec<String>,
}

/// Migration de clé en attente : les noms de colonnes seront résolus avant
/// émission (collision native → ID<nom court> ; doublon migré → suffixe _1, _2).
#[derive(Clone, Debug)]
pub(crate) struct Migration {
    pub(crate) proposees: Vec<String>,
    pub(crate) types: Vec<String>,
    pub(crate) nullable: bool,
    pub(crate) unique: bool,
    pub(crate) court_source: String,
    pub(crate) table_ref: String,
    pub(crate) cols_ref: Vec<String>,
    pub(crate) contrainte: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Table {
    pub(crate) nom: String,
    pub(crate) court: String,
    pub(crate) cols: Vec<Colonne>,
    pub(crate) pk: Vec<String>,
    pub(crate) migrations: Vec<Migration>,
    pub(crate) fks: Vec<CleEtrangere>,
    pub(crate) aks: Vec<CleAlternee>,
    pub(crate) deps: Vec<String>,
    /// table d'association (correspondance/porteuse) : PK = FK si pas d'identifiant propre
    pub(crate) est_association: bool,
    /// clé technique ID<TABLE> créée faute d'identifiant (retirée si un héritage fournit la PK)
    pub(crate) cle_technique: bool,
}

/// Colonnes natives d'une liste de rubriques : identifiants d'abord, puis les autres.
fn colonnes_natives(
    rubriques: &[Rubrique],
    sgbd: crate::domain::model::SgbD,
    params: Option<&ParametresLoo>,
    warnings: &mut Vec<String>,
) -> Vec<Colonne> {
    let native = |r: &Rubrique, warnings: &mut Vec<String>| Colonne {
        nom: normalise(&r.nom),
        sql: type_sql_with_warnings(r, sgbd, params, warnings),
        // NOT NULL si la case est cochée (champ 22) ou si la rubrique est
        // identifiant (clé primaire, NOT NULL implicite en SQL)
        nullable: !(r.not_null || r.identifiant),
        etrangere: false,
        unique: r.unique,
    };
    let mut cols: Vec<Colonne> = rubriques
        .iter()
        .filter(|r| r.identifiant)
        .map(|r| native(r, warnings))
        .collect();
    cols.extend(rubriques.iter().filter(|r| !r.identifiant).map(|r| native(r, warnings)));
    cols
}

/// Une association devient une table si elle est porteuse (rubriques propres),
/// n-aire (≥ 3 liens) ou n,n binaire. Sinon (binaire avec un côté max 1) la clé
/// migre par absorption et l'association n'a pas de table.
fn association_en_table(a: &Association, liens: &[&Lien]) -> bool {
    if !a.rubriques.is_empty() {
        return true;
    }
    if liens.len() > 2 {
        return true;
    }
    liens.len() == 2 && liens.iter().all(|l| max_n(l.card_entite))
}

/// Choisit le côté récepteur (qui reçoit la FK) et le côté source d'une
/// association binaire simple : reçoit le côté dont la cardinalité max vaut 1 ;
/// si les deux valent 1, reçoit le côté (1,1) s'il est seul, sinon le premier.
fn choisir_absorption(liens: &[&Lien]) -> (usize, usize) {
    let m0 = max_n(liens[0].card_entite);
    let m1 = max_n(liens[1].card_entite);
    if m0 && !m1 {
        return (1, 0);
    }
    if m1 && !m0 {
        return (0, 1);
    }
    let n0 = min_un(liens[0].card_entite);
    let n1 = min_un(liens[1].card_entite);
    if n0 && !n1 {
        (0, 1)
    } else if n1 && !n0 {
        (1, 0)
    } else {
        (0, 1) // (0,1)-(0,1) ou (1,1)-(1,1) invalide chez l'original : choix arbitraire documenté
    }
}

/// Dérive le MLD relationnel du document (règles en tête de fichier).
pub(crate) fn deriver(doc: &Document) -> Vec<Table> {
    let mut warnings = Vec::new();
    deriver_with_warnings(doc, &mut warnings)
}

pub(crate) fn deriver_with_warnings(
    doc: &Document,
    warnings: &mut Vec<String>,
) -> Vec<Table> {
    let params = parametres_custom_fresh(doc);
    deriver_impl(doc, params, warnings)
}

fn deriver_impl(
    doc: &Document,
    params: Option<&ParametresLoo>,
    warnings: &mut Vec<String>,
) -> Vec<Table> {
    // --- pré-passe : noms de toutes les tables, puis noms courts anti-collision ---
    // Les boîtes CDrawEntiteUML dupliquent les rubriques de leur relation parente :
    // ce sont des objets dessinés, pas des tables relationnelles supplémentaires.
    let mut tous_noms: Vec<String> = doc.entites.iter()
        .filter(|e| e.uml_loo.is_none())
        .map(|e| normalise(&e.nom))
        .collect();
    for a in &doc.associations {
        let liens: Vec<&Lien> = doc
            .liens
            .iter()
            .filter(|l| l.association_id == a.id)
            .collect();
        if liens.len() >= 2 && association_en_table(a, &liens) {
            tous_noms.push(normalise(&a.nom));
        }
    }
    let courts = calculer_courts(&tous_noms);
    let court_de = |nom: &str| courts.get(nom).cloned().unwrap_or_else(|| nom.to_string());

    // --- 1) tables des entités ---
    let mut tables: Vec<Table> = Vec::new();
    let mut index_entite: BTreeMap<u32, usize> = BTreeMap::new();
    // clé de chaque entité : (nom colonne, type SQL) — mise à jour par les héritages
    let mut pk: BTreeMap<u32, Vec<(String, String)>> = BTreeMap::new();
    for e in doc.entites.iter().filter(|e| e.uml_loo.is_none()) {
        let nom = normalise(&e.nom);
        let mut cols = colonnes_natives(&e.rubriques, doc.sgbd, params, warnings);
        let mut pk_cols: Vec<(String, String)> = e
            .rubriques
            .iter()
            .filter(|r| r.identifiant)
            .map(|r| (normalise(&r.nom), type_sql_with_warnings(r, doc.sgbd, params, warnings)))
            .collect();
        let mut cle_technique = false;
        if pk_cols.is_empty() {
            // clé technique ID<TABLE> (pas d'échantillon original sur ce cas)
            let technique = format!("ID{}", nom);
            let type_int = type_entier_with_warnings(doc.sgbd, warnings);
            cols.insert(
                0,
                Colonne {
                    nom: technique.clone(),
                    sql: type_int.clone(),
                    nullable: false,
                    etrangere: false,
                    unique: false,
                },
            );
            pk_cols = vec![(technique, type_int)];
            cle_technique = true;
        }
        pk.insert(e.id, pk_cols.clone());
        index_entite.insert(e.id, tables.len());
        tables.push(Table {
            court: court_de(&nom),
            nom,
            cols,
            pk: pk_cols.iter().map(|(n, _)| n.clone()).collect(),
            migrations: Vec::new(),
            fks: Vec::new(),
            aks: Vec::new(),
            deps: Vec::new(),
            est_association: false,
            cle_technique,
        });
    }

    // Migrations vers une entité, en attente de leur ordre d'enregistrement :
    // (id du lien récepteur ou de l'héritage, table cible, migration). Les ids
    // sont globaux et croissants dans les fichiers originaux.
    let mut migrations_entites: Vec<(u32, usize, Migration)> = Vec::new();

    // --- 2) héritages, parents avant enfants (chaînes) ---
    // enfant → héritage dont il est enfant (pour l'ordre de dérivation)
    let heritage_de: BTreeMap<u32, u32> = doc
        .heritages
        .iter()
        .flat_map(|h| h.enfants.iter().map(move |&c| (c, h.id)))
        .collect();
    let mut faits: BTreeMap<u32, bool> = BTreeMap::new();
    for _ in 0..doc.heritages.len().max(1) {
        let mut progres = false;
        for h in &doc.heritages {
            if faits.get(&h.id).copied().unwrap_or(false) {
                continue;
            }
            // la clé du parent doit être définitive (son propre héritage traité)
            if let Some(&hid) = heritage_de.get(&h.parent_id) {
                if !faits.get(&hid).copied().unwrap_or(false) {
                    continue;
                }
            }
            let Some(pk_parent) = pk.get(&h.parent_id).cloned() else {
                continue;
            };
            let Some(&pidx) = index_entite.get(&h.parent_id) else {
                continue;
            };
            let parent_nom = tables[pidx].nom.clone();
            let parent_court = tables[pidx].court.clone();
            for &cid in &h.enfants {
                let Some(&cidx) = index_entite.get(&cid) else {
                    continue;
                };
                if cidx == pidx {
                    continue;
                }
                let child_court = tables[cidx].court.clone();
                // Wine : sans identifiant propre, la clé du parent devient la
                // PK/FK de l'enfant (fixture) ; avec un identifiant propre et
                // migration décochée, l'enfant garde sa PK (Looping1.loo).
                // Le cas migration=1 reste non observé sur un fichier original.
                let parent_fournit_pk = h.migration_rubriques || tables[cidx].cle_technique;
                if parent_fournit_pk {
                    // un héritage fournit la PK : retirer la clé technique éventuelle
                    if tables[cidx].cle_technique {
                        let technique = format!("ID{}", tables[cidx].nom);
                        tables[cidx].cols.retain(|c| c.nom != technique);
                        tables[cidx].cle_technique = false;
                    }
                    // la clé du parent en tête de table (PK + FK de l'enfant)
                    let mut noms_inseres: Vec<String> = Vec::new();
                    for (k, (nom, typ)) in pk_parent.iter().enumerate() {
                        if !tables[cidx].cols.iter().any(|c| &c.nom == nom) {
                            let pos = k.min(tables[cidx].cols.len());
                            tables[cidx].cols.insert(
                                pos,
                                Colonne {
                                    nom: nom.clone(),
                                    sql: typ.clone(),
                                    nullable: false,
                                    etrangere: true,
                                    unique: false,
                                },
                            );
                        }
                        noms_inseres.push(nom.clone());
                    }
                    tables[cidx].pk = noms_inseres.clone();
                    tables[cidx].fks.push(CleEtrangere {
                        nom: format!("{}_{}_FK", child_court, parent_court),
                        cols: noms_inseres.clone(),
                        table_ref: parent_nom.clone(),
                        cols_ref: pk_parent.iter().map(|(n, _)| n.clone()).collect(),
                    });
                    if parent_nom != tables[cidx].nom {
                        tables[cidx].deps.push(parent_nom.clone());
                    }
                    // la clé héritée devient celle de l'enfant (petits-enfants, migrations)
                    let pk_enfant: Vec<(String, String)> = noms_inseres
                        .iter()
                        .map(|n| {
                            let typ = tables[cidx]
                                .cols
                                .iter()
                                .find(|c| &c.nom == n)
                                .map(|c| c.sql.clone())
                                .unwrap_or_else(|| type_entier_with_warnings(doc.sgbd, warnings));
                            (n.clone(), typ)
                        })
                        .collect();
                    pk.insert(cid, pk_enfant);
                } else {
                    // Looping1.loo original sous Wine : identifiant propre et
                    // migration=0 -> PK propre conservée. La FK parent rejoint
                    // les autres migrations dans l'ordre des enregistrements ;
                    // UNIQUE si la contrainte est d'exclusion (X/XT).
                    migrations_entites.push((
                        h.id,
                        cidx,
                        Migration {
                            proposees: pk_parent.iter().map(|(n, _)| n.clone()).collect(),
                            types: pk_parent.iter().map(|(_, ty)| ty.clone()).collect(),
                            nullable: false,
                            unique: matches!(
                                h.contrainte,
                                ContrainteHeritage::Exclusion | ContrainteHeritage::ExclusionTotale
                            ),
                            court_source: parent_court.clone(),
                            table_ref: parent_nom.clone(),
                            cols_ref: pk_parent.iter().map(|(n, _)| n.clone()).collect(),
                            contrainte: format!("{}_{}_FK", child_court, parent_court),
                        },
                    ));
                    if parent_nom != tables[cidx].nom {
                        tables[cidx].deps.push(parent_nom.clone());
                    }
                    // la PK de l'enfant reste la sienne : les migrations vers
                    // l'enfant visent sa propre clé (DEPARTEMENT/FONCTION).
                }
            }
            faits.insert(h.id, true);
            progres = true;
        }
        if !progres {
            break;
        }
    }

    // --- 3) tables d'association dans l'ordre du document ; absorptions en attente ---
    for a in &doc.associations {
        let liens: Vec<&Lien> = doc
            .liens
            .iter()
            .filter(|l| l.association_id == a.id)
            .collect();
        if liens.len() < 2 {
            continue;
        }
        if association_en_table(a, &liens) {
            // table de correspondance / porteuse
            let nom = normalise(&a.nom);
            let mut t = Table {
                court: court_de(&nom),
                nom,
                cols: colonnes_natives(&a.rubriques, doc.sgbd, params, warnings),
                pk: a
                    .rubriques
                    .iter()
                    .filter(|r| r.identifiant)
                    .map(|r| normalise(&r.nom))
                    .collect(),
                migrations: Vec::new(),
                fks: Vec::new(),
                aks: Vec::new(),
                deps: Vec::new(),
                est_association: true,
                cle_technique: false,
            };
            for l in &liens {
                let Some(e) = doc.entite(l.entite_id) else {
                    continue;
                };
                let Some(&sidx) = index_entite.get(&e.id) else {
                    continue;
                };
                let src_pk = pk.get(&e.id).cloned().unwrap_or_default();
                if src_pk.is_empty() {
                    continue;
                }
                let src_nom = tables[sidx].nom.clone();
                let src_court = tables[sidx].court.clone();
                t.migrations.push(Migration {
                    proposees: src_pk.iter().map(|(n, _)| n.clone()).collect(),
                    types: src_pk.iter().map(|(_, ty)| ty.clone()).collect(),
                    nullable: false,
                    unique: !max_n(l.card_entite),
                    court_source: src_court.clone(),
                    table_ref: src_nom.clone(),
                    cols_ref: src_pk.iter().map(|(n, _)| n.clone()).collect(),
                    contrainte: format!("{}_{}_FK", t.court, src_court),
                });
                if src_nom != t.nom {
                    t.deps.push(src_nom);
                }
            }
            tables.push(t);
        } else {
            // absorption binaire : la clé du côté source migre chez le récepteur
            let (i_rec, i_src) = choisir_absorption(&liens);
            let l_rec = liens[i_rec];
            let l_src = liens[i_src];
            let (Some(e_rec), Some(e_src)) =
                (doc.entite(l_rec.entite_id), doc.entite(l_src.entite_id))
            else {
                continue;
            };
            let (Some(&ridx), Some(&sidx)) =
                (index_entite.get(&e_rec.id), index_entite.get(&e_src.id))
            else {
                continue;
            };
            let src_pk = pk.get(&e_src.id).cloned().unwrap_or_default();
            if src_pk.is_empty() {
                continue;
            }
            let src_nom = tables[sidx].nom.clone();
            let src_court = tables[sidx].court.clone();
            let rec_court = tables[ridx].court.clone();
            let rec_nom = tables[ridx].nom.clone();
            migrations_entites.push((
                l_rec.id,
                ridx,
                Migration {
                    proposees: src_pk.iter().map(|(n, _)| n.clone()).collect(),
                    types: src_pk.iter().map(|(_, ty)| ty.clone()).collect(),
                    nullable: !min_un(l_rec.card_entite),
                    unique: !max_n(l_src.card_entite),
                    court_source: src_court.clone(),
                    table_ref: src_nom.clone(),
                    cols_ref: src_pk.iter().map(|(n, _)| n.clone()).collect(),
                    contrainte: format!("{}_{}_FK", rec_court, src_court),
                },
            ));
            if src_nom != rec_nom {
                tables[ridx].deps.push(src_nom);
            }
        }
    }

    // Wine : les colonnes migrées suivent l'ordre du lien récepteur (ou de
    // l'héritage), et non le regroupement par association.
    migrations_entites.sort_by_key(|(ordre, _, _)| *ordre);
    for (_, cid, migration) in migrations_entites {
        tables[cid].migrations.push(migration);
    }

    // --- 4) résolution des collisions de colonnes migrées, puis émission ---
    for t in &mut tables {
        let natifs: BTreeMap<String, bool> = t.cols.iter().map(|c| (c.nom.clone(), true)).collect();
        let mut utilises = natifs.clone();
        let migrations = std::mem::take(&mut t.migrations);
        let mut toutes_finales: Vec<String> = Vec::new();
        for m in &migrations {
            let mut finales: Vec<String> = Vec::new();
            for n in &m.proposees {
                let final_nom = if natifs.contains_key(n) {
                    // Collision avec une colonne native : ID<nom court source>.
                    let base = format!("ID{}", m.court_source);
                    let mut candidat = base.clone();
                    let mut suff = 2;
                    while utilises.contains_key(&candidat) {
                        candidat = format!("{}_{}", base, suff);
                        suff += 1;
                    }
                    candidat
                } else if utilises.contains_key(n) {
                    // Wine, fixture Looping1 : deux clés migrées IDTUTEUR donnent
                    // IDTUTEUR puis IDTUTEUR_1 (et non un renommage des deux).
                    let mut suff = 1;
                    let mut candidat = format!("{}_{}", n, suff);
                    while utilises.contains_key(&candidat) {
                        suff += 1;
                        candidat = format!("{}_{}", n, suff);
                    }
                    candidat
                } else {
                    n.clone()
                };
                utilises.insert(final_nom.clone(), true);
                finales.push(final_nom);
            }
            for (k, fnom) in finales.iter().enumerate() {
                t.cols.push(Colonne {
                    nom: fnom.clone(),
                    sql: m.types[k].clone(),
                    nullable: m.nullable,
                    etrangere: true,
                    unique: false,
                });
            }
            t.fks.push(CleEtrangere {
                nom: m.contrainte.clone(),
                cols: finales.clone(),
                table_ref: m.table_ref.clone(),
                cols_ref: m.cols_ref.clone(),
            });
            if m.unique {
                t.aks.push(CleAlternee {
                    nom: format!("{}_{}_AK", t.court, finales[0]),
                    cols: finales.clone(),
                });
            }
            toutes_finales.extend(finales);
        }
        // table de correspondance sans identifiant propre : PK = toutes les FK ;
        // entité sans identifiant ni héritage : clé technique (défensif, créée en étape 1)
        if t.pk.is_empty() && t.est_association {
            t.pk = toutes_finales;
        }
        if t.pk.is_empty() && !t.est_association {
            let technique = format!("ID{}", t.nom);
            t.cols.insert(
                0,
                Colonne {
                    nom: technique.clone(),
                    sql: type_entier_with_warnings(doc.sgbd, warnings),
                    nullable: false,
                    etrangere: false,
                    unique: false,
                },
            );
            t.pk = vec![technique];
        }
        t.deps.sort();
        t.deps.dedup();
    }

    tables
}
