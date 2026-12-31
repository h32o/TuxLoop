//! Lecture du script LDD embarqué, de la liste et des chaînes de paramètres.
//! Problèmes non fatals : seul le curseur avance, les avertissements s'accumulent.
//! Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use super::super::reader::Reader;

const NB_PARAMS_ANCIENS: usize = 86;
const NB_PARAMS_RECENTS: usize = 89;

/// Paramètres d'un en-tête récent complètement décodés.
pub(crate) struct ParamsRecents {
    pub(crate) liste: Vec<String>,
    pub(crate) valeurs: Vec<String>,
}

/// Contenu de l'en-tête après les zooms. Les anciens en-têtes n'ont pas de
/// liste et leurs 86 paramètres restent sur le chemin historique non rejoué.
pub(crate) struct ScriptLu {
    pub(crate) script: String,
    pub(crate) params_recents: Option<ParamsRecents>,
}

pub(crate) fn parse_script(r: &mut Reader, warn: &mut Vec<String>) -> ScriptLu {
    // --- script LDD (chaîne BOM) : une chaîne vide est valide, seule une
    // chaîne illisible/tronquée produit un avertissement.
    let script = r.bom().unwrap_or_else(|| {
        warn.push("script LDD embarqué introuvable".into());
        String::new()
    });
    // Détection du format de liste : après le script BOM, si les prochains
    // octets sont FF FE c'est un BOM de paramètre (ancien format, pas de
    // write_count de liste) ; sinon c'est un write_count (format récent).
    // v32 = u16 présent mais pas de write_count → détecté ici.
    let old_header = r.b.get(r.pos) == Some(&0xFF) && r.b.get(r.pos + 1) == Some(&0xFE);
    if old_header {
        // Ancien format (v26, v32) : pas de write_count de liste, 86 BOMs.
        // Conserver le chemin historique sans inventer de correspondance vers
        // les 89 paramètres du format récent.
        for _ in 0..NB_PARAMS_ANCIENS {
            if r.bom().is_none() { break; }
        }
        return ScriptLu { script, params_recents: None };
    }

    // Format récent : CStringList puis 89 chaînes BOM de paramètres.
    let (liste, liste_ok) = match r.csl() {
        Some(liste) => {
            if !liste.is_empty() {
                warn.push(format!(
                    "liste embarquée non vide ({} éléments) décodée sans interprétation métier",
                    liste.len()
                ));
            }
            (liste, true)
        }
        None => {
            warn.push("liste embarquée illisible".into());
            (Vec::new(), false)
        }
    };
    let mut valeurs = Vec::with_capacity(NB_PARAMS_RECENTS);
    for _ in 0..NB_PARAMS_RECENTS {
        match r.bom() {
            Some(valeur) => valeurs.push(valeur),
            None => {
                warn.push("paramètres d'en-tête tronqués".into());
                break;
            }
        }
    }
    let params_recents = if liste_ok && valeurs.len() == NB_PARAMS_RECENTS {
        Some(ParamsRecents { liste, valeurs })
    } else {
        None
    };
    ScriptLu { script, params_recents }
}
