//! Capture des chaînes CDrawArcHeritage originales.
//! Responsabilité : résoudre les propriétaires vers le modèle tout en gardant
//! les corps et l'ordre des records ; les ids restent ceux du fichier source.

use crate::domain::model::*;
use std::collections::{BTreeSet, HashMap};
use super::super::reader::Record;

fn est_arc_heritage(classe: &str) -> bool {
    matches!(classe, "CDrawArcHeritage" | "CDrawArcHeritageUML")
}

fn segment_autorise(rec: &Record, seulement_uml: bool) -> bool {
    est_arc_heritage(&rec.classe)
        && (!seulement_uml || rec.classe == "CDrawArcHeritageUML")
}

#[allow(clippy::too_many_arguments)]
fn chaine_brute_resolue(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    triangle: Option<i32>,
    heritages_raw: Option<&HashMap<i32, u32>>,
    seulement_uml: bool,
    amont: i32,
) -> Option<ArcChainLoo> {
    let record_de = |id: i32| -> Option<&Record> {
        par_id.get(&id).map(|&i| &records[i])
    };
    let garde_max = records.len().saturating_add(1);

    // Remonter aussi les éventuels segments UML pour capturer la chaîne entière.
    let mut premier = amont;
    let mut vus = Vec::new();
    for _ in 0..garde_max {
        let rec = record_de(premier)?;
        if !segment_autorise(rec, seulement_uml) { return None; }
        if vus.contains(&premier) { return None; }
        vus.push(premier);
        if rec.block[3] == 0 { break; }
        premier = rec.block[3];
    }
    if vus.len() > records.len() { return None; }

    // Constituer l'ensemble des segments et de leurs trois slots de texte.
    let mut ids: Vec<i32> = Vec::new();
    let mut courant = premier;
    for _ in 0..garde_max {
        if courant == 0 { break; }
        if ids.contains(&courant) { return None; }
        let rec = record_de(courant)?;
        if !segment_autorise(rec, seulement_uml) { return None; }
        ids.push(courant);
        for slot in 0..3 {
            let tid = rec.block[slot];
            if tid == 0 { continue; }
            let texte = record_de(tid)?;
            if texte.classe != "CDrawTexte" { return None; }
            if !ids.contains(&tid) { ids.push(tid); }
        }
        courant = rec.block[4];
    }
    if courant != 0 || ids.is_empty() { return None; }

    // Filtrer dans l'ordre de la collection, sans parcourir deux fois un id dupliqué.
    let mut bruts: Vec<ArcRecordLoo> = Vec::new();
    let mut vus: Vec<i32> = Vec::new();
    for rec in records {
        if !ids.contains(&rec.id) || vus.contains(&rec.id) { continue; }
        vus.push(rec.id);
        let brut = rec.block[5];
        let heritage = if est_arc_heritage(&rec.classe) {
            heritages_raw.and_then(|map| map.get(&brut)).copied()
        } else {
            None
        };
        let proprietaire = if est_arc_heritage(&rec.classe) && triangle == Some(brut) {
            ArcProprietaireLoo::Triangle
        } else if let Some(hid) = heritage {
            ArcProprietaireLoo::Heritage(hid)
        } else if brut == 0 {
            ArcProprietaireLoo::Inconnu(0)
        } else if ids.contains(&brut) {
            ArcProprietaireLoo::Segment(brut)
        } else if let Some(&i) = par_id.get(&brut) {
            let propre = &records[i];
            if matches!(propre.classe.as_str(), "CDrawEntite" | "CDrawEntiteUML") {
                match id_entite.get(&brut) {
                    Some(&eid) => ArcProprietaireLoo::Entite(eid),
                    None => ArcProprietaireLoo::Inconnu(brut),
                }
            } else {
                ArcProprietaireLoo::Inconnu(brut)
            }
        } else {
            ArcProprietaireLoo::Inconnu(brut)
        };
        bruts.push(ArcRecordLoo {
            id: rec.id,
            classe: rec.classe.clone(),
            corps: rec.corps_brut.clone(),
            block: rec.block,
            proprietaire,
            sommet: rec.sommet,
            arc_point: rec.arc_point,
            arc_extra: rec.arc_extra,
        });
    }
    if bruts.len() != ids.len() { return None; }
    let version = record_de(bruts.first()?.id)?.version;
    if bruts.iter().any(|r| {
        r.corps.len() < 104 || record_de(r.id).map(|source| source.version) != Some(version)
    }) {
        return None;
    }
    Some(ArcChainLoo { version, records: bruts, geometrie_invalidee: false })
}

/// Capture la chaîne sémantique contenant `amont`, dans l'ordre des records.
/// Retourne None si les liens sont cycliques ou incomplets : l'appelant pourra
/// alors utiliser la régénération sémantique au lieu de rejouer des données douteuses.
pub(crate) fn chaine_brute(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    triangle: i32,
    amont: i32,
) -> Option<ArcChainLoo> {
    chaine_brute_resolue(records, par_id, id_entite, Some(triangle), None, false, amont)
}

/// Préserve les chaînes UML autonomes non capturées par les héritages sémantiques.
/// Les composantes mixtes ou incomplètes sont signalées plutôt que dupliquées.
pub(crate) fn assemble_chaines_uml(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    doc: &mut Document,
    warn: &mut Vec<String>,
) {
    let heritages_raw: HashMap<i32, u32> = doc.heritages.iter()
        .filter_map(|h| h.loo_id.map(|raw| (raw, h.id)))
        .collect();
    let mut captures = BTreeSet::new();
    for chain in doc.heritages.iter()
        .flat_map(|h| h.liens_enfants.iter())
        .filter_map(|p| p.chain_loo.as_ref())
        .chain(doc.chaines_arc_uml_loo.iter())
    {
        for rec in &chain.records { captures.insert(rec.id); }
    }

    let mut nouvelles = Vec::new();
    for rec in records {
        if rec.classe != "CDrawArcHeritageUML" || captures.contains(&rec.id) { continue; }
        match chaine_brute_resolue(
            records, par_id, id_entite, None, Some(&heritages_raw), true, rec.id,
        ) {
            Some(chain) => {
                let chevauchement = chain.records.iter().any(|r| captures.contains(&r.id));
                for brut in &chain.records { captures.insert(brut.id); }
                if chevauchement {
                    warn.push(format!(
                        "chaîne UML autonome {} : chevauchement avec une chaîne déjà capturée", rec.id));
                } else {
                    nouvelles.push(chain);
                }
            }
            None => {
                captures.insert(rec.id);
                warn.push(format!(
                    "chaîne UML autonome {} illisible, records non préservés", rec.id));
            }
        }
    }
    doc.chaines_arc_uml_loo.extend(nouvelles);
}
