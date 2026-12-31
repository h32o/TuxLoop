//! Reconstruction des héritages et des propriétés de leurs liens enfants.
use crate::domain::model::*;
use std::collections::HashMap;
use super::super::reader::Record;
use super::heritage_arcs::chaine_brute;
use super::heritage_slot1::capture_slot1_heritage;
use super::heritage_rect::capture_rect_heritage;
use super::textes::capture_slot2_csl1_vide;

/// Reconstruit les héritages selon la règle de l'application originale
/// (rétro-ingénierie de Looping.exe, fonctions 0x1400d1860 / 0x1400a3670 /
/// 0x1400cf410 / 0x14009ee30) :
///   - seules les chaînes d'arcs CDrawArcHeritage comptent (masque 0x100 ; les
///     arcs CDrawArcHeritageUML sont une notation sans rôle, exclus) ;
///   - le rôle parent/enfant est persisté dans le fichier : l'élément marqueur
///     (champ 39 « m_d4 » = 3) du texte slot 2 du segment AMONT de chaque chaîne
///     (remontée des liens « segment précédent » m360) porte le champ 52
///     « m_114 » : non nul → chaîne du PARENT, nul → chaîne d'un ENFANT ;
///   - l'entité d'une chaîne : le propriétaire (m370) du segment amont s'il est
///     une entité, sinon le propriétaire du segment à l'autre bout (m368).
/// Vérifié octet par octet sur Looping1.loo (parent=TUTEUR m_114=1, enfants
/// MAITRE_DE_STAGE et ENSEIGNANT m_114=0, conforme au script LDD original).
pub(crate) fn assemble_heritages(
    records: &[Record],
    par_id: &HashMap<i32, usize>,
    id_entite: &HashMap<i32, u32>,
    doc: &mut Document,
    warn: &mut Vec<String>,
) {
    // arcs CDrawArcHeritage : id → (précédent m360, suivant m368, propriétaire m370, slots 1-3)
    let mut arcs: HashMap<i32, (i32, i32, i32, [i32; 3])> = HashMap::new();
    // Ordre de parcours = première apparition dans le fichier. Itérer la HashMap
    // rendrait la reconstruction non déterministe (deux exécutions du même
    // fichier produisaient des propriétaires d'arcs permutés) — correctif du
    // 2026-12-27. Les ids dupliqués ne sont parcourus qu'une fois, comme avant.
    let mut arc_ordre: Vec<i32> = Vec::new();
    for rec in records.iter() {
        if rec.classe != "CDrawArcHeritage" { continue; }
        if !arcs.contains_key(&rec.id) { arc_ordre.push(rec.id); }
        arcs.insert(rec.id, (rec.block[3], rec.block[4], rec.block[5],
            [rec.block[0], rec.block[1], rec.block[2]]));
    }
    // entité d'un record (si c'en est une)
    let entite_de = |loo_id: i32| -> Option<u32> {
        let &i = par_id.get(&loo_id)?;
        let rec = &records[i];
        if rec.classe == "CDrawEntite" || rec.classe == "CDrawEntiteUML" {
            id_entite.get(&loo_id).copied()
        } else {
            None
        }
    };
    for rec in records.iter() {
        if rec.classe != "CDrawHeritage" { continue; }
        let triangle = rec.id;
        // arcs reliés au triangle (propriétaire ou chaîne de jumeaux), BFS
        let mut atteignables: Vec<i32> = Vec::new();
        let mut file: Vec<i32> = vec![triangle];
        let mut vus_objets: Vec<i32> = vec![triangle];
        while let Some(courant) = file.pop() {
            for aid in &arc_ordre {
                let (prev, next, propri, _) = &arcs[aid];
                if vus_objets.contains(aid) && atteignables.contains(aid) { continue; }
                let touche = *propri == courant || *prev == courant || *next == courant;
                if !touche { continue; }
                if !atteignables.contains(aid) { atteignables.push(*aid); }
                if !vus_objets.contains(aid) { vus_objets.push(*aid); file.push(*aid); }
                if *propri != 0 && !vus_objets.contains(propri) {
                    vus_objets.push(*propri);
                    file.push(*propri);
                }
                for j in [*prev, *next] {
                    if j != 0 && !vus_objets.contains(&j) {
                        vus_objets.push(j);
                        file.push(j);
                    }
                }
            }
        }
        // regrouper en chaînes par le segment amont (remontée m360 jusqu'à 0)
        let mut chaines: HashMap<i32, Vec<i32>> = HashMap::new(); // amont → segments
        // Ordre de première apparition des chaînes (déterminisme 2026-12-27) :
        // c'est lui qui fixe l'ordre des enfants et des propriétés de liens.
        let mut chaines_ordre: Vec<i32> = Vec::new();
        for &aid in &atteignables {
            let mut amont = aid;
            let mut garde = 0;
            while let Some((prev, _, _, _)) = arcs.get(&amont) {
                if *prev == 0 || garde > 64 { break; }
                amont = *prev;
                garde += 1;
            }
            if !chaines.contains_key(&amont) { chaines_ordre.push(amont); }
            chaines.entry(amont).or_default().push(aid);
        }
        let mut parent: Option<u32> = None;
        let mut enfants: Vec<u32> = Vec::new();
        let mut liens_props: Vec<HeritageLienProps> = Vec::new();
        for amont in &chaines_ordre {
            let Some(&(prev, next, propri, labels)) = arcs.get(amont) else { continue };
            let _ = (prev, next);
            // entité de la chaîne : propriétaire du segment amont s'il est une
            // entité, sinon propriétaire du segment à l'autre bout (m368)
            let mut entite_chaine = entite_de(propri);
            if entite_chaine.is_none() {
                let mut bout = *amont;
                let mut garde = 0;
                while let Some((_, nxt, prop, _)) = arcs.get(&bout) {
                    if *nxt == 0 || garde > 64 { break; }
                    bout = *nxt;
                    garde += 1;
                    if let Some(e) = entite_de(*prop) { entite_chaine = Some(e); break; }
                }
                if entite_chaine.is_none() {
                    if let Some((_, _, prop, _)) = arcs.get(&bout) {
                        entite_chaine = entite_de(*prop);
                    }
                }
            }
            let Some(eid) = entite_chaine else {
                warn.push(format!("héritage {triangle} : chaîne {amont} sans entité"));
                continue;
            };
            // rôle : élément marqueur (champ 39 = 3) du texte slot 2 du segment
            // amont ; champ 52 (m_114) non nul → parent.
            // Les autres champs du dialogue « Lien » héritage sont aussi dans
            // cet élément genre 3 (REA 2026-12-27) :
            //   champ 52 = Surtype, champ 53 = Expression (BOM),
            //   champ 55 = Lissage, champ 44/45 = Afficher/Suffixer (INVERSÉS),
            //   champ 46 = Renommer (direct).
            let mut est_parent = false;
            let mut marqueur_trouve = false;
            let mut props = HeritageLienProps { entite_id: eid, ..Default::default() };
            if let Some(&ti) = par_id.get(&labels[0]) {
                let t = &records[ti];
                if t.classe == "CDrawTexte" {
                    props.nom_arc = t.csl1.join("\n");
                }
            }
            if let Some(&ti) = par_id.get(&labels[1]) {
                let t = &records[ti];
                if t.classe == "CDrawTexte" {
                    for el in &t.elements {
                        if el.d4 == 3 {
                            marqueur_trouve = true;
                            props.element_loo = Some(el.brut.clone());
                            if el.m114 != 0 { est_parent = true; }
                            props.surtype = el.m114 != 0;
                            props.expression = el.expression.clone();
                            props.lissage = el.lissage != 0;
                            // Champs 44/45 INVERSÉS dans le fichier : 0 = coché.
                            props.afficher = el.afficher_brut == 0;
                            props.suffixer = el.suffixer_brut == 0;
                            props.renommer = el.renommer != 0;
                        }
                    }
                }
            }
            if !marqueur_trouve {
                warn.push(format!("héritage {triangle} : chaîne {amont} sans marqueur de rôle"));
            }
            props.chain_loo = chaine_brute(records, par_id, id_entite, triangle, *amont);
            liens_props.push(props);
            if est_parent {
                if parent.is_none() { parent = Some(eid); }
                else { warn.push(format!("héritage {triangle} : plusieurs chaînes parent")); }
            } else if !enfants.contains(&eid) {
                enfants.push(eid);
            }
        }
        let Some(parent_id) = parent else {
            warn.push(format!("héritage {triangle} : parent introuvable"));
            continue;
        };
        enfants.retain(|&e| e != parent_id);
        // Textes du triangle (boîte « Héritage » de l'original, vérifié sous
        // Wine) : slot 0 = nom, slot 1 = contrainte + script SQL + position,
        // slot 2 = commentaire. Les CStringList sont jointes par « \n ».
        let texte_slot = |slot: usize| -> Option<&Record> {
            let tid = rec.block[slot];
            if tid == 0 { return None; }
            let &ti = par_id.get(&tid)?;
            let t = &records[ti];
            if t.classe != "CDrawTexte" { return None; }
            Some(t)
        };
        let nom = texte_slot(0).map(|t| t.csl1.join("\n")).unwrap_or_default();
        let commentaire = texte_slot(2).map(|t| t.csl1.join("\n")).unwrap_or_default();
        let (script_sql, position) = texte_slot(1)
            .map(|t| (t.csl2.join("\n"), t.v4d8))
            .unwrap_or_default();
        // Contrainte X/T/XT : champ 51 (m_110) du premier élément de genre 0
        // (d4 = 0) des textes du triangle — slot 1 (texte central) d'abord,
        // puis slots 0 et 2. Valeur lue/écrite à +0x110 par la boîte de
        // dialogue « Héritage » de l'original (vérifié sous Wine : 1 → « X »,
        // 2 → « T », 3 → « XT »).
        let mut contrainte = ContrainteHeritage::Aucune;
        'slots: for slot in [1usize, 0, 2] {
            let Some(t) = texte_slot(slot) else { continue; };
            for el in &t.elements {
                if el.d4 != 0 { continue; }
                if !(0..=3).contains(&el.m110) {
                    warn.push(format!(
                        "héritage {triangle} : code de contrainte inconnu ({})", el.m110));
                }
                contrainte = ContrainteHeritage::depuis_code(el.m110);
                break 'slots;
            }
        }
        let hid = doc.next_id();
        let mut heritage = Heritage {
            id: hid,
            loo_id: Some(rec.id),
            parent_id,
            enfants,
            contrainte,
            migration_rubriques: rec.heritage_migration != 0,
            nom,
            commentaire,
            script_sql,
            position,
            slot1_loo: None,
            rect_loo: None,
            geometrie_loo_invalidee: false,
            slot2_csl1_loo: capture_slot2_csl1_vide(records, par_id, rec),
            liens_enfants: liens_props,
        };
        heritage.slot1_loo = capture_slot1_heritage(records, par_id, rec, &heritage);
        heritage.rect_loo = capture_rect_heritage(rec, &heritage, doc);
        doc.heritages.push(heritage);
    }
}
