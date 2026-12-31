//! Passe « héritages » : triangle CDrawHeritage, ses trois textes et les
//! chaînes d'arcs CDrawArcHeritage du parent puis de chaque enfant.
//! Extrait de serialize.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use super::super::plan::{W, Plan};
use super::super::templates::*;
use super::heritage_arc::{chaine_absolue_invalide, plan_chaine_brute_mcd};
use super::heritage_slot1::element_contrainte;
use super::heritage_rect::rects_heritage_pour_ecriture;

pub(crate) fn plan_heritages(doc: &Document, plan: &mut Plan) {
    // Règle de l'application originale : chaque participante (parent ET enfants)
    // est reliée au triangle par une chaîne d'arcs CDrawArcHeritage ; le rôle
    // est porté par l'élément marqueur (champ 39 = 3) du texte slot 2 du segment
    // amont de la chaîne, champ 52 (m_114) = 1 pour le parent, 0 pour un enfant.
    // Les arcs CDrawArcHeritageUML autonomes sont réémis dans la passe suivante.
    for (k, h) in doc.heritages.iter().enumerate() {
        let Some(&id_parent) = plan.id_entite.iter().find(|(m, _)| *m == h.parent_id).map(|(_, l)| l) else {
            plan.avertissements.push(format!("héritage {} : parent introuvable, ignoré", h.id));
            continue;
        };
        let id_h = plan.new_id();
        plan.id_heritage.push((h.id, id_h));
        let id_nom = plan.new_id();
        let id_milieu = plan.new_id();
        let id_vide = plan.new_id();
        // Repli générique : triangle centré au-dessus du parent.
        let parent = doc.entite(h.parent_id);
        let (px, py, pl) = parent.map(|e| (e.x, e.y, e.largeur)).unwrap_or((0.0, 0.0, 150.0));
        let cx = px + pl / 2.0;
        let cy = py - 140.0;
        let r1 = [cx as i32 - 30, cy as i32 - 15, cx as i32 + 30, cy as i32 + 15];
        let r2 = [r1[0] - 7, r1[1] - 2, r1[2] + 7, r1[3] + 2];
        let (r1, r2) = match rects_heritage_pour_ecriture(doc, h, plan) {
            Some(g) => (g.rect, g.rect2),
            None => (r1, r2),
        };
        let mut w = W::new();
        w.u16(0);
        for v in r1 { w.i32(v); }
        for v in r2 { w.i32(v); }
        // @+0x418 : case « migration de toutes les rubriques du surtype vers les
        // sous-types » (lue/écrite par l'original seulement si version ≥ 51)
        w.i32(if h.migration_rubriques { 1 } else { 0 });
        plan.push("CDrawHeritage", BASE_HERITAGE, id_h, &w.b,
            [id_nom, id_milieu, id_vide, 0, 0, 0]);
        // Slots du triangle (boîte « Héritage » de l'original, vérifié sous
        // Wine) : slot 0 = nom, slot 1 = contrainte + script SQL + position,
        // slot 2 = commentaire ; une entrée de CStringList par ligne.
        let lignes = |s: &str| -> Vec<String> {
            s.split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
                .collect()
        };
        let nom = if h.nom.is_empty() { format!("Heritage {}", k + 1) } else { h.nom.clone() };
        let sql_lignes = if h.script_sql.is_empty() { Vec::new() } else { lignes(&h.script_sql) };
        let com_lignes = if !h.commentaire.is_empty() {
            lignes(&h.commentaire)
        } else if let Some(csl1) = &h.slot2_csl1_loo {
            csl1.clone()
        } else {
            vec![String::new()]
        };
        plan.push_texte_ex(id_nom, &lignes(&nom), &[], 0, &[], 0, 0, 0, 0, id_h);
        let element_milieu = element_contrainte(h, plan);
        plan.push_texte_ex(id_milieu, &[String::new()], &sql_lignes, h.position,
            &element_milieu, 1, 1, 0, 0, id_h);
        plan.push_texte_ex(id_vide, &com_lignes, &[], 0, &[], 0, 2, 0, 0, id_h);
        // participants : le parent puis chaque enfant
        let mut participants: Vec<(i32, bool, u32)> = vec![(id_parent, true, h.parent_id)];
        for &enfant in &h.enfants {
            match plan.id_entite.iter().find(|(m, _)| *m == enfant).map(|(_, l)| *l) {
                Some(id_e) => participants.push((id_e, false, enfant)),
                None => plan.avertissements.push(format!("héritage {} : enfant introuvable, ignoré", h.id)),
            }
        }
        let mut w = W::new();
        w.i32(0); w.i32(0); w.i32(0);
        w.bom("");
        let corps_arc = w.b.clone();
        for (n, (id_e, est_parent, model_eid)) in participants.iter().enumerate() {
            let props = h.liens_enfants.iter().find(|p| p.entite_id == *model_eid);
            if let Some(chain) = props.and_then(|p| p.chain_loo.as_ref()) {
                if chaine_absolue_invalide(doc, h, chain) {
                    plan.avertissements.push(format!(
                        "héritage {} : chaîne du participant {} non rejouée (coordonnées absolues invalidées), régénération générique",
                        h.id, model_eid
                    ));
                } else if plan_chaine_brute_mcd(chain, id_h, plan) {
                    continue;
                }
            }
            let nom_arc = props
                .map(|p| p.nom_arc.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("A_H {}", k * 16 + n + 1));
            // Élément genre 3 avec les propriétés du dialogue « Lien » héritage.
            // Si des props existent pour cette entité, on les utilise ; sinon
            // valeurs par défaut (surtype = est_parent, afficher/suffixer cochés).
            let elem = if let Some(props) = props {
                props.element_loo.clone()
                    .unwrap_or_else(|| Plan::element_heritage_full(props))
            } else {
                let default_props = crate::domain::model::HeritageLienProps {
                    entite_id: *model_eid,
                    nom_arc: String::new(),
                    element_loo: None,
                    chain_loo: None,
                    surtype: *est_parent,
                    expression: String::new(),
                    lissage: false,
                    afficher: true,
                    suffixer: true,
                    renommer: false,
                };
                Plan::element_heritage_full(&default_props)
            };
            let id_a1 = plan.new_id();
            let id_a2 = plan.new_id();
            let id_anom = plan.new_id();
            let id_role = plan.new_id();
            let id_avide = plan.new_id();
            let id_q1 = plan.new_id();
            let id_q2 = plan.new_id();
            let id_q3 = plan.new_id();
            // Original : le premier arc porte A_H + le rôle et m360=0. Son
            // propriétaire est le triangle pour un parent, l'entité pour un enfant.
            let (proprio_a1, proprio_a2) = if *est_parent { (id_h, *id_e) } else { (*id_e, id_h) };
            plan.push("CDrawArcHeritage", BASE_ARCHERITAGE, id_a1, &corps_arc,
                [id_anom, id_role, id_avide, 0, id_a2, proprio_a1]);
            plan.push("CDrawArcHeritage", BASE_ARCHERITAGE, id_a2, &corps_arc,
                [id_q1, id_q2, id_q3, id_a1, 0, proprio_a2]);
            plan.push_texte(id_anom, &[nom_arc], &[], 0, 0, 0, 0, id_a1);
            plan.push_texte(id_role, &[String::new()], &elem, 1, 1, 0, 0, id_a1);
            plan.push_texte(id_avide, &[String::new()], &[], 0, 2, 0, 0, id_a1);
            // Second arc : ??? puis deux textes vides, comme les 17 paires lues.
            plan.push_texte(id_q1, &["???".into()], &[], 0, 0, 0, 0, id_a2);
            plan.push_texte(id_q2, &[String::new()], &[], 0, 1, 0, 0, id_a2);
            plan.push_texte(id_q3, &[String::new()], &[], 0, 2, 0, 0, id_a2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::loo_write::plan::Rec;

    fn id(rec: &Rec) -> i32 {
        i32::from_le_bytes(rec.corps[100..104].try_into().unwrap())
    }

    fn texte<'a>(plan: &'a Plan, arc: &Rec, slot: usize) -> &'a Rec {
        let id_texte = arc.block[slot];
        plan.records.iter().find(|r| id(r) == id_texte).expect("texte du slot")
    }

    fn contient_utf16(rec: &Rec, texte: &str) -> bool {
        let octets: Vec<u8> = texte.encode_utf16().flat_map(u16::to_le_bytes).collect();
        rec.corps.windows(octets.len()).any(|w| w == octets)
    }

    fn verifie_paire(a: &Rec, b: &Rec) {
        assert_eq!(a.block[3], 0);
        assert_eq!(a.block[4], id(b));
        assert_eq!(b.block[3], id(a));
        assert_eq!(b.block[4], 0);
        for arc in [a, b] {
            for slot in 0..3 {
                assert_ne!(arc.block[slot], 0, "slot de texte manquant");
            }
        }
    }

    #[test]
    fn paires_parent_enfant_et_six_textes() {
        let mut doc = Document::neuf();
        for (id, nom) in [(1, "P"), (2, "E")] {
            doc.entites.push(Entite {
                id,
                nom: nom.into(),
                commentaire: String::new(),
                x: 0.0,
                y: 140.0,
                largeur: 150.0,
                hauteur_stockee: Some(60),
                uml_loo: None,
                slot2_csl1_loo: None,
                textes_loo: None,
                rubriques: Vec::new(),
            });
        }
        doc.heritages.push(Heritage {
            id: 3,
            loo_id: None,
            parent_id: 1,
            enfants: vec![2],
            contrainte: ContrainteHeritage::Aucune,
            migration_rubriques: false,
            nom: "H".into(),
            commentaire: String::new(),
            script_sql: String::new(),
            position: 0,
            slot1_loo: None,
            rect_loo: None,
            geometrie_loo_invalidee: false,
            slot2_csl1_loo: None,
            liens_enfants: vec![
                HeritageLienProps {
                    entite_id: 1,
                    nom_arc: "A_H 1461".into(),
                    surtype: true,
                    afficher: true,
                    suffixer: true,
                    ..Default::default()
                },
                HeritageLienProps {
                    entite_id: 2,
                    nom_arc: "A_H 1101".into(),
                    surtype: false,
                    afficher: true,
                    suffixer: true,
                    ..Default::default()
                },
            ],
        });
        let mut plan = Plan::new();
        plan.id_entite = vec![(1, 101), (2, 102)];
        plan_heritages(&doc, &mut plan);

        let arcs: Vec<&Rec> = plan.records.iter()
            .filter(|r| r.classe == "CDrawArcHeritage")
            .collect();
        assert_eq!(arcs.len(), 4);
        let id_h = arcs[0].block[5];
        assert_eq!(arcs[1].block[5], 101, "second arc du parent = entité");
        assert_eq!(arcs[2].block[5], 102, "premier arc de l'enfant = entité");
        assert_eq!(arcs[3].block[5], id_h, "second arc de l'enfant = triangle");
        verifie_paire(arcs[0], arcs[1]);
        verifie_paire(arcs[2], arcs[3]);
        assert!(contient_utf16(texte(&plan, arcs[0], 0), "A_H 1461"));
        assert!(contient_utf16(texte(&plan, arcs[1], 0), "???"));
        assert!(contient_utf16(texte(&plan, arcs[2], 0), "A_H 1101"));
        assert!(contient_utf16(texte(&plan, arcs[3], 0), "???"));
    }
}
