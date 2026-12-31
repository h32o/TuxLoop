//! infra/storage.rs — Ouverture / enregistrement du document (JSON ou .loo).

use crate::domain::model::Document;
use std::path::Path;

/// Enregistre le document : .loo → format binaire Looping, sinon JSON.
/// Renvoie les avertissements du sérialiseur (éléments non preservés).
/// L'extension est comparée sans tenir compte de la casse (.loo, .Loo, .LOO…).
pub fn enregistrer(doc: &Document, chemin: &Path) -> Result<Vec<String>, String> {
    if chemin.extension().and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("loo"))
        .unwrap_or(false)
    {
        let (octets, avertissements) = super::loo_write::serialize(doc);
        std::fs::write(chemin, octets).map_err(|e| e.to_string())?;
        Ok(avertissements)
    } else {
        let json = serde_json::to_string_pretty(doc).map_err(|e| e.to_string())?;
        std::fs::write(chemin, json).map_err(|e| e.to_string())?;
        Ok(Vec::new())
    }
}

/// Ouvre un document JSON
pub fn ouvrir(chemin: &Path) -> Result<Document, String> {
    let contenu = std::fs::read_to_string(chemin).map_err(|e| e.to_string())?;
    serde_json::from_str(&contenu).map_err(|e| e.to_string())
}

/// Ouvre un fichier : .loo → parseur binaire, sinon JSON.
/// L'extension est comparée sans tenir compte de la casse (.loo, .Loo, .LOO…).
pub fn ouvrir_nimporte(chemin: &Path) -> Result<(Document, Vec<String>), String> {
    if chemin.extension().and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("loo"))
        .unwrap_or(false)
    {
        let b = std::fs::read(chemin).map_err(|e| e.to_string())?;
        let r = super::loo::parse(&b)?;
        Ok((r.document, r.avertissements))
    } else {
        Ok((ouvrir(chemin)?, Vec::new()))
    }
}
