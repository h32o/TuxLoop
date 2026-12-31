//! Régression déterminisme (2026-12-27) : deux parsings indépendants du même
//! fichier doivent produire le même document, dans le même ordre. Détecte toute
//! itération de HashMap qui piloterait la reconstruction (ordre de hachage
//! aléatoire d'une instance à l'autre, donc d'un parsing à l'autre).
//! Lance : cargo test --release

use tuxloop::infra::loo;
use tuxloop::infra::loo_write;

fn echantillons() -> Vec<std::path::PathBuf> {
    fn collecte(dir: &std::path::Path, v: &mut Vec<std::path::PathBuf>) {
        for entree in std::fs::read_dir(dir).expect("dossier fixtures manquant") {
            let entree = entree.unwrap();
            let chemin = entree.path();
            let type_fichier = entree.file_type().unwrap();
            let est_loo = chemin
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("loo"))
                .unwrap_or(false);
            if type_fichier.is_dir() {
                collecte(&chemin, v);
            } else if type_fichier.is_file() && est_loo {
                v.push(chemin);
            }
        }
    }

    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
    let mut v: Vec<std::path::PathBuf> = Vec::new();
    collecte(std::path::Path::new(dir), &mut v);
    v.sort();
    assert_eq!(v.len(), 29, "nombre de fixtures publiques inattendu");
    v
}

#[test]
fn parse_deux_fois_donne_le_meme_document() {
    let fichiers = echantillons();
    assert!(!fichiers.is_empty(), "aucun échantillon .loo trouvé");
    for f in &fichiers {
        let octets = std::fs::read(f).unwrap();
        match (loo::parse(&octets), loo::parse(&octets)) {
            (Ok(ra), Ok(rb)) => {
                assert_eq!(ra.document, rb.document, "document instable pour {}", f.display());
                assert_eq!(ra.avertissements, rb.avertissements,
                    "avertissements instables pour {}", f.display());
            }
            (Err(ea), Err(eb)) => assert_eq!(ea, eb, "erreur instable pour {}", f.display()),
            (a, b) => panic!("résultat instable pour {} : Ok={} / Ok={}",
                f.display(), a.is_ok(), b.is_ok()),
        }
    }
}

#[test]
fn conversions_independantes_donnent_les_memes_octets() {
    for f in echantillons() {
        let octets = std::fs::read(&f).unwrap();
        let Ok(r1) = loo::parse(&octets) else { continue };
        let Ok(r2) = loo::parse(&octets) else { continue };
        let (a, wa) = loo_write::serialize(&r1.document);
        let (b, wb) = loo_write::serialize(&r2.document);
        assert_eq!(a, b, "octets instables pour {}", f.display());
        assert_eq!(wa, wb, "avertissements d'écriture instables pour {}", f.display());
    }
}
