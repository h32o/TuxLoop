//! Construction du document applicatif à partir du flux binaire .loo.
//! Responsabilité : orchestrer les passes de lecture et d'assemblage.
//! Extrait de infra/loo.rs le 2026-12-27 (refactoring SOLID), puis découpé
//! le 2026-12-27 : chaque passe vit dans `parse/` (en-tête, script, collection,
//! liaison, ids, entités, textes libres, tracés, illustrations, liens, défauts).
//! L'ordre des passes dans `parse` est contractuel : il détermine les ids
//! modèle, l'ordre des vecteurs et l'ordre des avertissements.

use crate::domain::model::*;
use super::reader::Reader;

mod entete;
mod script;
mod collection;
mod liaison;
mod ids;
mod entites;
mod textes_libres;
mod tracees;
mod textes_attaches;
mod illustrations;
mod liens;
mod arc_contrainte_textes;
#[cfg(test)]
mod arc_contrainte_textes_tests;

use collection::{Collection, parse_collection};
use entete::{init_document, parse_entete};
use entites::assemble_entites_relations;
use ids::{ModelIds, build_par_id};
use illustrations::assemble_illustrations;
use liaison::parse_liaison;
use liens::assemble_phase_liens;
use script::parse_script;
use textes_libres::assemble_textes_libres;
use tracees::assemble_tracees;
use arc_contrainte_textes::reparer_textes_manquants_arcs_contrainte;

pub struct ParseResult {
    pub document: Document,
    pub avertissements: Vec<String>,
}

/// Parse un fichier .loo ; renvoie le modèle applicatif.
pub fn parse(b: &[u8]) -> Result<ParseResult, String> {
    let mut warn: Vec<String> = Vec::new();
    if b.len() < 0x18 + 2188 {
        return Err("Fichier trop court pour être un .loo de Looping".into());
    }
    let mut r = Reader::new(b);

    let entete = parse_entete(&mut r, &mut warn)?;
    let script = parse_script(&mut r, &mut warn);
    let Collection { mut records, walk_ok } = parse_collection(&mut r, entete.version, &mut warn)?;
    let blocks_ok = parse_liaison(&mut r, &mut records, walk_ok, b.len(), &mut warn);
    // Défauts de l'original au chargement pour les références de textes
    // manquantes des arcs de contrainte, avant l'indexation des ids.
    reparer_textes_manquants_arcs_contrainte(&mut records, blocks_ok, &mut warn);

    // ================= assemblage =================
    let mut doc = init_document(entete, script);
    // index id .loo → index de record, puis id .loo → id modèle
    let par_id = build_par_id(&records);
    let mut ids = ModelIds::nouveau();

    // Ordre contractuel : ne pas réordonner ces passes.
    assemble_entites_relations(&records, &par_id, &mut doc, &mut ids);
    assemble_textes_libres(&records, &mut doc);
    assemble_tracees(&records, &par_id, blocks_ok, &mut doc, &mut warn);
    assemble_illustrations(&records, &par_id, blocks_ok, &mut doc, &mut ids, &mut warn);
    assemble_phase_liens(&records, &par_id, &ids, blocks_ok, &mut doc, &mut warn);

    // Aucune valeur par défaut n'est injectée à l'import : les clés, rubriques
    // et noms absents du fichier original doivent rester absents. Les objets
    // créés dans Tuxloop reçoivent leurs défauts dans Document::ajouter_*.
    Ok(ParseResult { document: doc, avertissements: warn })
}
