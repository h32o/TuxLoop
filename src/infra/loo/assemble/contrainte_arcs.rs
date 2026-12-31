//! Capture des paires CDrawArcContrainte originales.
//! Responsabilité : préserver les corps et les propriétaires sans modifier la
//! reconstruction sémantique existante des liens de contraintes.

use crate::domain::model::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use super::super::reader::Record;

fn cible_de(
    brut: i32,
    id_entite: &HashMap<i32, u32>,
    id_relation: &HashMap<i32, u32>,
) -> Option<ContrainteCibleLoo> {
    if let Some(&id) = id_entite.get(&brut) {
        Some(ContrainteCibleLoo { id, genre: ContrainteCibleGenreLoo::Entite })
    } else if let Some(&id) = id_relation.get(&brut) {
        Some(ContrainteCibleLoo { id, genre: ContrainteCibleGenreLoo::Association })
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn capture_paire(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    rec: &Record,
    autre: &Record,
    id_entite: &HashMap<i32, u32>,
    id_relation: &HashMap<i32, u32>,
    id_contrainte: &HashMap<i32, u32>,
) -> Option<(u32, ContrainteArcLienLoo)> {
    let proprietaire_rec = records.get(par_id.get(&rec.block[5]).copied()?)?;
    let proprietaire_autre = records.get(par_id.get(&autre.block[5]).copied()?)?;
    let (arc_ct, arc_cible, brut_ct, brut_cible, cible) =
        if proprietaire_rec.classe == "CDrawContrainte" {
            let cible = cible_de(autre.block[5], id_entite, id_relation)?;
            (rec, autre, rec.block[5], autre.block[5], cible)
        } else if proprietaire_autre.classe == "CDrawContrainte" {
            let cible = cible_de(rec.block[5], id_entite, id_relation)?;
            (autre, rec, autre.block[5], rec.block[5], cible)
        } else {
            return None;
        };
    let contrainte_id = *id_contrainte.get(&brut_ct)?;

    // Le rejeu scoped conserve la forme complète observée : deux arcs et leurs
    // six textes. Toute forme absente retourne au writer sémantique.
    let mut ids = BTreeSet::new();
    ids.insert(arc_ct.id);
    ids.insert(arc_cible.id);
    for arc in [arc_ct, arc_cible] {
        if arc.version != 51 { return None; }
        for slot in 0..3 {
            let tid = arc.block[slot];
            if tid == 0 { return None; }
            let texte = records.get(par_id.get(&tid).copied()?)?;
            if texte.classe != "CDrawTexte" { return None; }
            ids.insert(tid);
        }
    }
    if ids.len() != 8 { return None; }

    let mut bruts = Vec::new();
    let mut vus = BTreeSet::new();
    for source in records {
        if !ids.contains(&source.id) { continue; }
        if !vus.insert(source.id) || source.version != 51 || source.corps_brut.len() < 104 {
            return None;
        }
        let brut = source.block[5];
        let proprietaire = if ids.contains(&brut) {
            ContrainteArcProprietaireLoo::Segment(brut)
        } else if brut == brut_ct {
            ContrainteArcProprietaireLoo::Contrainte
        } else if brut == brut_cible {
            ContrainteArcProprietaireLoo::Cible
        } else {
            return None;
        };
        match source.classe.as_str() {
            "CDrawArcContrainte" => {
                let attendu = if source.id == arc_ct.id {
                    ContrainteArcProprietaireLoo::Contrainte
                } else if source.id == arc_cible.id {
                    ContrainteArcProprietaireLoo::Cible
                } else {
                    return None;
                };
                if proprietaire != attendu { return None; }
            }
            "CDrawTexte" => {
                if !matches!(proprietaire, ContrainteArcProprietaireLoo::Segment(_)) {
                    return None;
                }
            }
            _ => return None,
        }
        bruts.push(ContrainteArcRecordLoo {
            id: source.id,
            classe: source.classe.clone(),
            corps: source.corps_brut.clone(),
            block: source.block,
            proprietaire,
            arc_point: source.arc_point,
            arc_extra: source.arc_extra,
        });
    }
    if bruts.len() != 8 { return None; }

    Some((contrainte_id, ContrainteArcLienLoo { cible, records: bruts }))
}

fn cibles_modele(
    entites: &[Entite],
    associations: &[Association],
    liens: &[u32],
) -> Option<Vec<ContrainteCibleLoo>> {
    liens.iter().map(|&id| {
        if entites.iter().any(|e| e.id == id) {
            Some(ContrainteCibleLoo { id, genre: ContrainteCibleGenreLoo::Entite })
        } else if associations.iter().any(|a| a.id == id) {
            Some(ContrainteCibleLoo { id, genre: ContrainteCibleGenreLoo::Association })
        } else {
            None
        }
    }).collect()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn assemble_contrainte_arcs(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    id_relation: &HashMap<i32, u32>,
    id_contrainte: &HashMap<i32, u32>,
    doc: &mut Document,
    warn: &mut Vec<String>,
) {
    let arcs: HashMap<i32, &Record> = records.iter()
        .filter(|r| r.classe == "CDrawArcContrainte")
        .map(|r| (r.id, r))
        .collect();
    let mut vues = BTreeSet::new();
    let mut chaines: BTreeMap<u32, Vec<ContrainteArcLienLoo>> = BTreeMap::new();

    for rec in records {
        if rec.classe != "CDrawArcContrainte" { continue; }
        let jumeau = if rec.block[3] != 0 { rec.block[3] } else { rec.block[4] };
        if jumeau == 0 { continue; }
        let cle = if rec.id < jumeau { (rec.id, jumeau) } else { (jumeau, rec.id) };
        if !vues.insert(cle) { continue; }
        let Some(&autre) = arcs.get(&jumeau) else { continue };
        let retour = if autre.block[3] != 0 { autre.block[3] } else { autre.block[4] };
        if retour != rec.id { continue; }
        if let Some((contrainte_id, chaine)) = capture_paire(
            records, par_id, rec, autre, id_entite, id_relation, id_contrainte,
        ) {
            chaines.entry(contrainte_id).or_default().push(chaine);
        }
    }

    let version = doc.version;
    let Document { illustrations, entites, associations, .. } = doc;
    for ill in illustrations.iter_mut() {
        let Illustration::Contrainte { id, liens, arcs_loo, .. } = ill else { continue };
        let captures = chaines.remove(id);
        let actuelles = cibles_modele(entites, associations, liens);
        let mut conserves = None;

        if let Some(bruts) = captures {
            let cibles_brutes: Vec<ContrainteCibleLoo> =
                bruts.iter().map(|c| c.cible).collect();
            if bruts.len() == liens.len()
                && actuelles.as_ref() == Some(&cibles_brutes)
            {
                conserves = Some(ContrainteArcsLoo {
                    version: 51,
                    semantics: ContrainteArcsSemanticsLoo {
                        contrainte_id: *id,
                        cibles: cibles_brutes,
                    },
                    liens: bruts,
                });
            } else {
                warn.push(format!(
                    "contrainte {id} : cibles des arcs bruts différentes des liens, régénération sémantique"
                ));
            }
        } else if version == 51 && !liens.is_empty() {
            warn.push(format!(
                "contrainte {id} : paires v51 non capturées, régénération sémantique"
            ));
        }
        *arcs_loo = conserves;
    }
}
