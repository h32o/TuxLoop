//! Réémission d'une chaîne d'arcs d'héritage originale.
//! Responsabilité : valider le layout brut, assigner les nouveaux ids et
//! remapper les liens sans modifier les autres octets des records.

use crate::domain::model::*;
use super::super::plan::Plan;
use std::collections::{BTreeMap, BTreeSet};

fn classe_statique(classe: &str) -> Option<&'static str> {
    match classe {
        "CDrawArcHeritage" => Some("CDrawArcHeritage"),
        "CDrawArcHeritageUML" => Some("CDrawArcHeritageUML"),
        "CDrawTexte" => Some("CDrawTexte"),
        _ => None,
    }
}

/// Rejoue une chaîne v51 sans normaliser ses slots, notamment pour l'UML autonome.
pub(crate) fn plan_chaine_brute(chain: &ArcChainLoo, id_h: i32, plan: &mut Plan) -> bool {
    plan_chaine_brute_impl(chain, id_h, plan, false)
}

/// Rejoue une chaîne MCD en créant les trois textes des arcs terminaux dont les
/// slots sont tous nuls, forme normalisée par le chargement original.
/// Retourne false si une référence existante ne peut pas être résolue.
pub(crate) fn plan_chaine_brute_mcd(chain: &ArcChainLoo, id_h: i32, plan: &mut Plan) -> bool {
    plan_chaine_brute_impl(chain, id_h, plan, true)
}

fn geometrie_proprietaire_invalide(doc: &Document, h: &Heritage) -> bool {
    h.geometrie_loo_invalidee
        || (h.rect_loo.is_some() && doc.rectangles_heritage_frais(h).is_none())
}

/// Seules les coordonnées absolues sont bloquées : une chaîne relative peut
/// suivre les nouveaux ids. Un rect absent sans marqueur reste le comportement
/// historique des anciens JSON et des layouts non capturés.
pub(crate) fn chaine_absolue_invalide(
    doc: &Document,
    h: &Heritage,
    chain: &ArcChainLoo,
) -> bool {
    !chaine_geometrie_relative(chain)
        && (chain.geometrie_invalidee || geometrie_proprietaire_invalide(doc, h))
}

fn chaine_autonome_absolue_invalide(doc: &Document, chain: &ArcChainLoo) -> bool {
    if chaine_geometrie_relative(chain) {
        return false;
    }
    if chain.geometrie_invalidee {
        return true;
    }
    // Toute dépendance à un propriétaire invalidé bloque la chaîne. Sans
    // propriétaire Heritage direct ni marqueur, une édition JSON d'une chaîne
    // liée seulement à des entités reste le comportement historique documenté :
    // les anciens JSON ne contiennent pas d'empreinte pour la distinguer.
    chain.records.iter().any(|rec| {
        let ArcProprietaireLoo::Heritage(id) = rec.proprietaire else {
            return false;
        };
        doc.heritages.iter().any(|h| {
            h.id == id && geometrie_proprietaire_invalide(doc, h)
        })
    })
}

fn plan_chaine_brute_impl(
    chain: &ArcChainLoo,
    id_h: i32,
    plan: &mut Plan,
    completer_slots_mcd: bool,
) -> bool {
    if chain.version != 51 || chain.records.is_empty() { return false; }
    let anciens: BTreeSet<i32> = chain.records.iter().map(|r| r.id).collect();
    if anciens.len() != chain.records.len() || anciens.contains(&0) { return false; }

    // Toute la chaîne est validée avant la première assignment d'id : un échec
    // ne laisse donc aucun record partiel dans le plan.
    for rec in &chain.records {
        if classe_statique(&rec.classe).is_none() || rec.corps.len() < 104 { return false; }
        if (0..5).any(|k| rec.block[k] != 0 && !anciens.contains(&rec.block[k])) {
            return false;
        }
        match rec.proprietaire {
            ArcProprietaireLoo::Triangle if id_h != 0 => {}
            ArcProprietaireLoo::Heritage(hid)
                if plan.id_heritage.iter().any(|(m, _)| *m == hid) => {}
            ArcProprietaireLoo::Inconnu(0) => {}
            ArcProprietaireLoo::Segment(id) if anciens.contains(&id) => {}
            ArcProprietaireLoo::Entite(eid)
                if plan.id_entite.iter().any(|(m, _)| *m == eid) => {}
            _ => return false,
        }
    }

    let mut nouveaux: BTreeMap<i32, i32> = BTreeMap::new();
    for rec in &chain.records {
        nouveaux.insert(rec.id, plan.new_id());
    }
    let mut textes_manquants = Vec::new();
    for rec in &chain.records {
        let mut block = [0; 6];
        for k in 0..5 {
            block[k] = if rec.block[k] == 0 { 0 } else { nouveaux[&rec.block[k]] };
        }
        block[5] = match rec.proprietaire {
            ArcProprietaireLoo::Triangle => id_h,
            ArcProprietaireLoo::Heritage(hid) => plan.id_heritage.iter()
                .find(|(m, _)| *m == hid).map(|(_, l)| *l).unwrap(),
            ArcProprietaireLoo::Entite(eid) => plan.id_entite.iter()
                .find(|(m, _)| *m == eid).map(|(_, l)| *l).unwrap(),
            ArcProprietaireLoo::Segment(id) => nouveaux[&id],
            ArcProprietaireLoo::Inconnu(_) => 0,
        };
        let id_arc = nouveaux[&rec.id];
        if completer_slots_mcd
            && rec.classe == "CDrawArcHeritage"
            && block[3] != 0
            && block[4] == 0
            && block[..3].iter().all(|&id| id == 0)
        {
            for slot in 0..3 {
                let id_texte = plan.new_id();
                block[slot] = id_texte;
                textes_manquants.push((id_texte, slot, id_arc));
            }
        }
        let classe = classe_statique(&rec.classe).unwrap();
        if !plan.push_brut(classe, rec.corps.clone(), id_arc, block,
            rec.sommet, rec.arc_point, rec.arc_extra) {
            return false;
        }
    }
    for (id_texte, slot, id_arc) in textes_manquants {
        let texte = if slot == 0 { "???" } else { "" };
        plan.push_texte(id_texte, &[texte.to_string()], &[], 0, slot as u16, 0, 0, id_arc);
    }
    true
}

/// Réémet les chaînes UML autonomes après l'assignment des ids des triangles.
pub(crate) fn plan_chaines_uml(doc: &Document, plan: &mut Plan) {
    for (index, chain) in doc.chaines_arc_uml_loo.iter().enumerate() {
        if chaine_autonome_absolue_invalide(doc, chain) {
            plan.avertissements.push(format!(
                "chaîne UML autonome {} : coordonnées absolues invalidées, chaîne ignorée",
                index + 1));
        } else if !plan_chaine_brute(chain, 0, plan) {
            plan.avertissements.push(format!(
                "chaîne UML autonome {} : propriétaires impossibles à remapper, chaîne ignorée",
                index + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: i32, classe: &str, block: [i32; 6], proprietaire: ArcProprietaireLoo) -> ArcRecordLoo {
        ArcRecordLoo {
            id,
            classe: classe.into(),
            corps: vec![0x5A; 170],
            block,
            proprietaire,
            sommet: None,
            arc_point: None,
            arc_extra: None,
        }
    }

    #[test]
    fn remappe_ids_liens_et_proprietaires_sans_toucher_au_corps() {
        let chain = ArcChainLoo {
            version: 51,
            records: vec![
                record(10, "CDrawArcHeritage", [30, 0, 0, 0, 11, 99], ArcProprietaireLoo::Triangle),
                record(11, "CDrawArcHeritage", [0; 6], ArcProprietaireLoo::Entite(7)) ,
                record(30, "CDrawTexte", [0, 0, 0, 0, 0, 10], ArcProprietaireLoo::Segment(10)),
            ],
            geometrie_invalidee: false,
        };
        // Le second arc est relié au premier dans les deux sens.
        let mut chain = chain;
        chain.records[1].block = [0, 0, 0, 10, 0, 99];
        let mut plan = Plan::new();
        plan.id_entite = vec![(7, 102)];
        assert!(plan_chaine_brute(&chain, 101, &mut plan));
        assert_eq!(plan.records.len(), 3);
        assert_eq!(plan.records[0].block, [3, 0, 0, 0, 2, 101]);
        assert_eq!(plan.records[1].block, [0, 0, 0, 1, 0, 102]);
        assert_eq!(plan.records[2].block, [0, 0, 0, 0, 0, 1]);
        for (rec, ancien) in plan.records.iter().zip(&chain.records) {
            assert_eq!(&rec.corps[..100], &ancien.corps[..100]);
            assert_eq!(&rec.corps[104..], &ancien.corps[104..]);
        }
    }

    #[test]
    fn remappe_un_heritage_autonome_et_son_crattach_brut() {
        let mut arc = record(
            10,
            "CDrawArcHeritageUML",
            [0; 6],
            ArcProprietaireLoo::Heritage(42),
        );
        arc.arc_extra = Some([0xAB; 14]);
        let chain = ArcChainLoo { version: 51, records: vec![arc], geometrie_invalidee: false };
        let mut plan = Plan::new();
        plan.id_heritage = vec![(7, 102), (42, 101)];

        assert!(plan_chaine_brute(&chain, 0, &mut plan));
        assert_eq!(plan.records[0].block[5], 101);
        assert_eq!(plan.records[0].arc_extra, Some([0xAB; 14]));
    }

    #[test]
    fn refuse_une_reference_externe_sans_emission_partielle() {
        let chain = ArcChainLoo {
            version: 51,
            records: vec![record(
                10,
                "CDrawArcHeritage",
                [999, 0, 0, 0, 0, 99],
                ArcProprietaireLoo::Triangle,
            )],
            geometrie_invalidee: false,
        };
        let mut plan = Plan::new();
        assert!(!plan_chaine_brute(&chain, 101, &mut plan));
        assert!(plan.records.is_empty());
        assert_eq!(plan.next_id, 1);
    }

    #[test]
    fn complete_seulement_les_arcs_terminaux_mcd_a_trois_slots_nuls() {
        let chain = ArcChainLoo {
            version: 51,
            records: vec![
                record(10, "CDrawArcHeritage", [0, 0, 0, 11, 0, 99], ArcProprietaireLoo::Entite(7)),
                record(11, "CDrawArcHeritage", [0, 0, 0, 0, 10, 99], ArcProprietaireLoo::Triangle),
            ],
            geometrie_invalidee: false,
        };
        let mut plan = Plan::new();
        plan.id_entite = vec![(7, 102)];
        assert!(plan_chaine_brute_mcd(&chain, 101, &mut plan));
        assert_eq!(plan.records.len(), 5);
        assert_eq!(plan.records[0].block, [3, 4, 5, 2, 0, 102]);
        assert_eq!(plan.records[1].block, [0, 0, 0, 0, 1, 101]);

        let mut attendu = Plan::new();
        attendu.push_texte(3, &["???".into()], &[], 0, 0, 0, 0, 1);
        attendu.push_texte(4, &[String::new()], &[], 0, 1, 0, 0, 1);
        attendu.push_texte(5, &[String::new()], &[], 0, 2, 0, 0, 1);
        for i in 0..3 {
            assert_eq!(plan.records[i + 2].corps, attendu.records[i].corps);
            assert_eq!(plan.records[i + 2].block, attendu.records[i].block);
        }

        let mut brut = Plan::new();
        brut.id_entite = vec![(7, 102)];
        assert!(plan_chaine_brute(&chain, 101, &mut brut));
        assert_eq!(brut.records.len(), 2);
        assert_eq!(brut.records[0].block[..3], [0, 0, 0]);
        assert_eq!(brut.records[1].block[..3], [0, 0, 0]);
    }
}
