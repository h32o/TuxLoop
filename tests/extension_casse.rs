//! Vérifie que l'ouverture détecte le format .loo sans tenir compte de la casse
//! de l'extension (.loo, .Loo, .LOO).

use std::path::PathBuf;
use tuxloop::domain::model::Document;
use tuxloop::infra::loo_write;

fn repertoire_temporaire(nom: &str) -> PathBuf {
    let repertoire = std::env::temp_dir()
        .join(format!("tuxloop-extension-{nom}-{}", std::process::id()));
    std::fs::create_dir_all(&repertoire).expect("création du répertoire temporaire");
    repertoire
}

fn document_loo_synthetique() -> Vec<u8> {
    let mut doc = Document::neuf();
    doc.ajouter_entite(0.0, 0.0);
    loo_write::serialize(&doc).0
}

#[test]
fn extension_loo_insensible_casse() {
    let data = document_loo_synthetique();
    let repertoire = repertoire_temporaire("loo");

    for ext in &["loo", "Loo", "LOO", "lOo"] {
        let path = repertoire.join(format!("test_casse.{}", ext));
        std::fs::write(&path, &data).expect("écriture fixture");
        let result = tuxloop::infra::storage::ouvrir_nimporte(path.as_path());
        assert!(result.is_ok(), "échec ouverture avec extension .{}", ext);
        let (doc, _warn) = result.unwrap();
        assert!(!doc.entites.is_empty(), "document vide avec extension .{}", ext);
        eprintln!("  .{} → OK ({} entités)", ext, doc.entites.len());
        std::fs::remove_file(&path).ok();
    }
    std::fs::remove_dir_all(&repertoire).ok();
}

#[test]
fn extension_json_insensible_casse() {
    let doc = Document::neuf();
    let json = serde_json::to_string_pretty(&doc).expect("sérialisation");
    let repertoire = repertoire_temporaire("json");

    for ext in &["json", "JSON", "Json"] {
        let path = repertoire.join(format!("test_casse.{}", ext));
        std::fs::write(&path, &json).expect("écriture fixture");
        let result = tuxloop::infra::storage::ouvrir_nimporte(path.as_path());
        assert!(result.is_ok(), "échec ouverture JSON avec extension .{}", ext);
        eprintln!("  .{} → OK (JSON)", ext);
        std::fs::remove_file(&path).ok();
    }
    std::fs::remove_dir_all(&repertoire).ok();
}
