//! Round-trip synthétique : les types et rayons des contraintes survivent
//! à une écriture, une lecture et une seconde écriture.

use tuxloop::domain::model::{rayon_type_contrainte, Document, Illustration};
use tuxloop::infra::{loo, loo_write};

fn document_contraintes() -> Document {
    let mut doc = Document::neuf();
    for (index, type_contrainte) in [0, 1, 2, 3, 4].into_iter().enumerate() {
        let id = doc.next_id();
        doc.illustrations.push(Illustration::Contrainte {
            id,
            x: 100.0 + index as f32 * 50.0,
            y: 100.0,
            rayon: rayon_type_contrainte(type_contrainte),
            type_contrainte,
            nom: format!("Contrainte {}", index + 1),
            commentaire: String::new(),
            script_sql: String::new(),
            textes_loo: None,
            arcs_loo: None,
            rect_loo: None,
            liens: Vec::new(),
        });
    }
    doc
}

#[test]
fn contrainte_type_round_trip() {
    let (data, _) = loo_write::serialize(&document_contraintes());
    let result = loo::parse(&data).expect("parse initial");
    let doc = result.document;

    // Collecter les types initiaux
    let types_avant: Vec<(u32, i32, i32, String)> = doc.illustrations.iter()
        .filter_map(|ill| {
            if let tuxloop::domain::model::Illustration::Contrainte {
                id, rayon, type_contrainte, nom, ..
            } = ill {
                Some((*id, *rayon, *type_contrainte, nom.clone()))
            } else {
                None
            }
        })
        .collect();

    eprintln!("=== Avant écriture ===");
    for (id, rayon, t, nom) in &types_avant {
        eprintln!("  id={} rayon={} type={} nom={:?}", id, rayon, t, nom);
    }
    assert_eq!(types_avant.len(), 5, "devrait avoir 5 contraintes");

    // Écrire
    let (bytes, warnings) = loo_write::serialize(&doc);
    for w in &warnings {
        eprintln!("  ! warn: {}", w);
    }

    // Relire
    let result2 = loo::parse(&bytes).expect("parse après écriture");
    let doc2 = result2.document;

    let types_apres: Vec<(u32, i32, i32, String)> = doc2.illustrations.iter()
        .filter_map(|ill| {
            if let tuxloop::domain::model::Illustration::Contrainte {
                id, rayon, type_contrainte, nom, ..
            } = ill {
                Some((*id, *rayon, *type_contrainte, nom.clone()))
            } else {
                None
            }
        })
        .collect();

    eprintln!("=== Après réécriture ===");
    for (id, rayon, t, nom) in &types_apres {
        eprintln!("  id={} rayon={} type={} nom={:?}", id, rayon, t, nom);
    }

    assert_eq!(types_apres.len(), 5, "devrait avoir 5 contraintes après round-trip");

    // Vérifier que les types correspondent (par position, car les ids changent)
    let mut avant_tri = types_avant.clone();
    let mut apres_tri = types_apres.clone();
    avant_tri.sort_by_key(|(_, _, t, _)| *t);
    apres_tri.sort_by_key(|(_, _, t, _)| *t);

    for (a, b) in avant_tri.iter().zip(apres_tri.iter()) {
        assert_eq!(a.2, b.2, "type devrait être préservé: {:?} vs {:?}", a, b);
        assert_eq!(a.1, b.1, "rayon devrait être préservé: {:?} vs {:?}", a, b);
    }

    eprintln!("=== OK : types et rayons préservés ===");
}
