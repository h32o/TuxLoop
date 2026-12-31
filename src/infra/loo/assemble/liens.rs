//! Reconstruction des liens entité-association et de leurs cardinalités.
use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::regular_chain::capture_regular_chain;

/// Reconstruit les liens à partir des chaînes d'arcs (blocs de liaison).
///
/// Format des chaînes (vérifié sur cassure_work.loo avant/après et
/// cassure_example.loo) :
///   - arc côté entité   : block[3]=0, block[4]=arc suivant, block[5]=id entité
///   - arc de cassure    : block[3]=arc précédent, block[4]=arc suivant,
///                         block[5]=0, arc_point=Some((x,y)) (CRattach drapeau=0)
///   - arc côté association : block[3]=arc précédent, block[4]=0,
///                         block[5]=id association
/// Sans cassure : paire symétrique entité↔association (block[4]/block[3]).
pub(crate) fn assemble_liens(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    id_relation: &HashMap<i32, u32>,
    doc: &mut Document,
    warn: &mut Vec<String>,
) {
    // Index de tous les arcs CDrawArc par id.
    let mut arcs: HashMap<i32, &Record> = HashMap::new();
    for rec in records.iter() {
        if rec.classe != "CDrawArc" { continue; }
        arcs.insert(rec.id, rec);
    }

    let mut vus: std::collections::HashSet<i32> = std::collections::HashSet::new();

    // Point de départ : arcs en tête de chaîne (block[3]=0, block[4]!=0).
    // La tête peut être côté entité OU côté association selon le fichier —
    // on détecte les deux en résolvant les propriétaires aux deux extrémités.
    for rec in records.iter() {
        if rec.classe != "CDrawArc" || vus.contains(&rec.id) { continue; }
        if rec.block[3] != 0 { continue; } // pas une tête de chaîne
        if rec.block[4] == 0 { continue; } // arc isolé sans jumeau
        let propriet = rec.block[5];
        if propriet == 0 { continue; } // arc de cassure ne peut pas être une tête

        // Parcourir la chaîne via block[4] jusqu'au bout (block[4]=0).
        let mut chain_points: Vec<[f32; 2]> = Vec::new();
        let mut chain_labels: Vec<i32> = vec![rec.block[0], rec.block[1], rec.block[2]];
        let mut chain_arc_ids: Vec<i32> = vec![rec.id];
        let mut end_propriet: i32 = 0;
        let mut cur_id = rec.id;
        let mut chain_ok = true;
        vus.insert(cur_id);

        for _ in 0..64 { // garde-fou contre les cycles
            let cur = arcs[&cur_id];
            let next_id = cur.block[4];
            if next_id == 0 {
                // Bout de chaîne : cur est l'arc terminal.
                end_propriet = cur.block[5];
                if cur_id != rec.id {
                    chain_labels.extend_from_slice(&[cur.block[0], cur.block[1], cur.block[2]]);
                }
                break;
            }
            let Some(&next) = arcs.get(&next_id) else {
                warn.push(format!("lien {cur_id} : arc {next_id} introuvable"));
                chain_ok = false;
                break;
            };
            if vus.contains(&next_id) {
                warn.push(format!("lien {cur_id} : cycle détecté à l'arc {next_id}"));
                chain_ok = false;
                break;
            }
            vus.insert(next_id);
            chain_arc_ids.push(next_id);

            if next.block[5] == 0 {
                // Arc de cassure : collecter le point et continuer.
                if let Some([x, y]) = next.arc_point {
                    chain_points.push([x as f32, y as f32]);
                }
                cur_id = next_id;
                continue;
            }
            // Arc terminal avec propriétaire : c'est le bout de la chaîne.
            end_propriet = next.block[5];
            chain_labels.extend_from_slice(&[next.block[0], next.block[1], next.block[2]]);
            break;
        }

        if !chain_ok || end_propriet == 0 { continue; }

        // Résoudre les deux extrémités et conserver le propriétaire de la tête.
        let (ent, asso, head_owner) = match (id_entite.get(&propriet), id_relation.get(&propriet)) {
            (Some(e), None) => match id_relation.get(&end_propriet) {
                Some(a) => (*e, *a, RegularLinkHeadOwnerLoo::Entite),
                None => { warn.push(format!("lien {}: association absente", rec.id)); continue; }
            },
            (None, Some(a)) => match id_entite.get(&end_propriet) {
                Some(e) => (*e, *a, RegularLinkHeadOwnerLoo::Association),
                None => { warn.push(format!("lien {}: entité absente", rec.id)); continue; }
            },
            _ => { warn.push(format!("lien {}: propriétaires non résolus", rec.id)); continue; }
        };
        if head_owner == RegularLinkHeadOwnerLoo::Association {
            chain_points.reverse();
        }
        let etiquette = if rec.block[0] == 0 {
            RegularLinkLabelLoo::Absent
        } else {
            match par_id.get(&rec.block[0]) {
                Some(&i) if records[i].classe == "CDrawTexte" => {
                    RegularLinkLabelLoo::Texte(records[i].csl1.join("\n"))
                }
                _ => {
                    warn.push(format!("lien {}: étiquette de tête illisible", rec.id));
                    RegularLinkLabelLoo::Auto
                }
            }
        };
        let layout = RegularLinkLayout { head_owner, etiquette };

// Cardinalités et rôle : dans les ÉLÉMENTS du texte étiquette u4dc=1
        // (block[1] de l'arc côté entité, csl1=['2']).
        // Structure (REA 2026-12-27, scratchpad/rea-link-fields-findings.md) :
        //   elem[0] genre 1 = cardinalité : champ 40=code (0=0,1 1=1,1 2=0,n 3=1,n 4=perso),
        //     champ 21=Identifiant relatif, champs 41/42=Min/Max (BOM) si code=4.
        //   elem[1] genre 2 = rôle (optionnel) : champ 43=libellé (BOM),
        //     champ 44=Afficher (INVERSÉ: 0=coché), champ 45=Suffixer (INVERSÉ),
        //     champ 46=Renommer (direct).
        let mut code_ent: Option<i32> = None;
        let mut code_asso: Option<i32> = None;
        let mut identifiant_relatif = false;
        let mut card_min: Option<u32> = None;
        let mut card_max: Option<u32> = None;
        let mut role_libelle = String::new();
        let mut role_afficher = false;
        let mut suffixer_cles = false;
        let mut renommer_cle = false;
        let mut lissage = false;

        for lbl in chain_labels.iter() {
            if *lbl == 0 { continue; }
            let Some(&i) = par_id.get(lbl) else { continue };
            let t = &records[i];
            if t.classe != "CDrawTexte" { continue; }
            let est_carte = t.csl1.iter().any(|s| s == "2") || t.texte == "2";
            if !est_carte { continue; }

            if t.u4dc == 1 {
                let mut found_card = false;
                for el in &t.elements {
                    match el.d4 {
                        1 => {
                            code_ent = Some(el.card_code);
                            found_card = true;
                            identifiant_relatif = el.identifiant_relatif != 0;
                            lissage = el.lissage != 0;
                            if el.card_code == 4 {
                                card_min = el.card_min.parse::<u32>().ok();
                                card_max = el.card_max.parse::<u32>().ok();
                            }
                        }
                        2 => {
                            role_libelle = el.role_libelle.clone();
                            role_afficher = el.afficher_brut == 0;
                            suffixer_cles = el.suffixer_brut == 0;
                            renommer_cle = el.renommer != 0;
                        }
                        _ => {}
                    }
                }
                if !found_card {
                    code_ent = Some(2); // 0,n par défaut (comportement historique)
                }
            } else if t.u4dc == 2 {
                // Côté association : élément genre 1 si présent, sinon 0,n par défaut
                // (comportement historique : code_carte renvoyait 2 sans élément).
                let mut found = false;
                for el in &t.elements {
                    if el.d4 == 1 {
                        code_asso = Some(el.card_code);
                        found = true;
                    }
                }
                if !found {
                    code_asso = Some(2); // 0,n par défaut
                }
            }
        }

        let card_entite = if code_ent == Some(4) {
            match (card_min, card_max) {
                (Some(0), Some(1)) => Cardinalite::ZeroUn,
                (Some(1), Some(1)) => Cardinalite::UnUn,
                (Some(1), _) => Cardinalite::UnN,
                _ => Cardinalite::ZeroN,
            }
        } else {
            code_ent.map(Cardinalite::depuis_code).unwrap_or(Cardinalite::UnN)
        };

        let lid = doc.next_id();
        let mut lien = Lien {
            id: lid,
            entite_id: ent,
            association_id: asso,
            card_entite,
            card_asso: code_asso.map(Cardinalite::depuis_code).unwrap_or(Cardinalite::ZeroN),
            points: chain_points,
            role_libelle,
            role_afficher,
            identifiant_relatif,
            card_min,
            card_max,
            suffixer_cles,
            renommer_cle,
            lissage,
            layout_loo: Some(layout),
            chain_loo: None,
        };
        if rec.version == 51 {
            match capture_regular_chain(
                records, par_id, id_entite, id_relation, &chain_arc_ids, &lien,
            ) {
                Some(chain) => lien.chain_loo = Some(chain),
                None => warn.push(format!(
                    "lien {}: chaîne v51 non capturée, régénération sémantique", rec.id
                )),
            }
        }
        doc.liens.push(lien);
        if code_ent.is_none() || code_asso.is_none() {
            warn.push(format!("lien {}: cardinalités incomplètes", rec.id));
        }
    }
}
