//! Lecture de l'en-tête .loo et décodage des réglages du blob (couleurs,
//! modes de formalisme, champs de rendu), puis report dans le document neuf.
//! Extrait de parse.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use super::super::reader::Reader;
use super::script::ScriptLu;

/// Réglages lus dans l'en-tête et le blob de 2188 octets.
pub(crate) struct Entete<'a> {
    pub(crate) version: i32,
    pub(crate) grille: u32,
    pub(crate) blob: &'a [u8],
    pub(crate) zooms: [i32; 4],
    pub(crate) couleurs: CouleursDoc,
    /// Mode SGBD brut (blob+0x1c0, mem doc+0x52c).
    pub(crate) mode_sgbd: i32,
    pub(crate) mode_mcd: i32,
    pub(crate) mode_uml: i32,
    pub(crate) arrondi_asso: [i32; 2],
    pub(crate) hauteur_entete: i32,
    pub(crate) hauteur_entete_uml: i32,
    pub(crate) ombre_decalage: i32,
    pub(crate) notation: i32,
}

pub(crate) fn parse_entete<'a>(r: &mut Reader<'a>, warn: &mut Vec<String>) -> Result<Entete<'a>, String> {
    // --- en-tête (structure exacte de la version 51) ---
    let _aire_x = r.i32().ok_or("aire manquante")?;
    let _aire_y = r.i32().ok_or("aire manquante")?;
    let _fond = r.i32().unwrap_or(0xf0f0f0);
    let grille = r.i32().unwrap_or(10).max(1) as u32;
    r.u16().ok_or("en-tête tronqué")?; // @0x10
    r.u16().ok_or("en-tête tronqué")?; // @0x12
    r.i32().ok_or("en-tête tronqué")?; // @0x14 (couleur 0x0080c0c0)
    let blob = r.raw(2188).ok_or("blob manquant")?;
    let version = i32::from_le_bytes([blob[0], blob[1], blob[2], blob[3]]);
    r.version = version;

    // Couleurs du document dans le blob (REA 2026-12-27 :
    // scratchpad/rea-themes-findings.md §4). Format COLORREF Windows :
    // i32 LE = 0x00BBGGRR → extraire R=(v&0xFF), G=((v>>8)&0xFF), B=((v>>16)&0xFF).
    let couleur_blob = |off: usize, defaut: [u8; 3]| -> [u8; 3] {
        if off + 4 <= blob.len() {
            let v = i32::from_le_bytes([blob[off], blob[off+1], blob[off+2], blob[off+3]]);
            if v != 0 {
                return [(v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8];
            }
        }
        defaut
    };
    let couleurs = CouleursDoc {
        fond_feuille: couleur_blob(0x24, [0xF0, 0xF0, 0xF0]),
        fond_entite: couleur_blob(0x28, [0xFF, 0xFF, 0x80]),
        fond_assoc: couleur_blob(0x2C, [0x00, 0xFF, 0xFF]),
        fond_entete: couleur_blob(0x698, [0xFF, 0xDF, 0x80]),
        // REA 2026-12-27 : heritage m_7b0 (varie selon les fichiers : #E0E080
        // dans cassure_example.loo, #C0C000 dans mcd.loo) et ombre m_554.
        fond_heritage: couleur_blob(0x444, [0xC0, 0xC0, 0x00]),
        ombre: couleur_blob(0x1E8, [0xC0, 0xC0, 0xC0]),
    };

    // Modes de formalisme dans le blob (REA 2026-12-27 :
    // scratchpad/rea-formalism-modes-findings.md §2-3).
    // Le blob est un dump mémoire brut de l'objet settings [mem 0x36c, mem 0xBF8).
    // blob+X ↔ mem 0x36c+X. MCD mode = m_7c0 → blob+0x454. UML mode = m_a80 → blob+0x714.
    let i32_blob = |off: usize| -> i32 {
        if off + 4 <= blob.len() {
            i32::from_le_bytes([blob[off], blob[off+1], blob[off+2], blob[off+3]])
        } else {
            0
        }
    };
    let mode_sgbd = i32_blob(0x1C0); // mem doc+0x52c : 0..8 nommés, 9..19 repli Access, 20 custom
    if SgbD::depuis_mode(mode_sgbd).is_none() {
        warn.push(format!(
            "mode SGBD original inconnu ({mode_sgbd}) : valeur brute conservée, aucune conversion silencieuse"
        ));
    }
    let mode_mcd = i32_blob(0x454); // 0=Standard, 1=Flèche pour DF, 2=Asso simplifiée
    let mode_uml = i32_blob(0x714); // 0=Standard, 1=Simplifié
    // Champs de rendu (REA 2026-12-27 : scratchpad/rea-render-entite-findings.md
    // §5.4 + rea-render-relation-findings.md ; valeurs vérifiées par
    // scratchpad/dump_render_fields.py sur cassure_example/mcd/Exercice-entreprise).
    let arrondi_asso = [i32_blob(0x1C8), i32_blob(0x1CC)]; // m_534/m_538 = 60×60
    let hauteur_entete = i32_blob(0x1C4);                  // m_530 = 30
    // FUN_140074c20, chargement : avant v35, m_a14 est initialisé à 30 ;
    // dans tous les cas, il est relevé à m_538/2 si nécessaire.
    let hauteur_entete_uml = if version < 35 { 30 } else { i32_blob(0x6A8) }
        .max(arrondi_asso[1] / 2);
    let ombre_decalage = i32_blob(0x1E4);                  // m_550 = 5
    let notation = i32_blob(0x6B4);                        // m_a20 : 0=Flèche DF, 1=Crow's foot
    if version != 51 {
        warn.push(format!("version du format {version} ≠ 51 : layout adaptatif activé"));
    }
    // Note : le layout d'en-tête v51 (4×i32 + u16 @0x8b4) est conservé pour toutes
    // les versions — vérifié empiriquement sur le fichier v26 de l'utilisateur :
    // la collection est bien à 0xa10 avec 1474 records. Les checks de version dans
    // CLoopingDoc::Serialize affectent des valeurs par défaut, pas le layout binaire.
    // Quatre entiers de zoom, conservés bruts : les deux premiers correspondent
    // au zoom MCD visible dans les captures original-Wine (50, 100, 119 %).
    let zooms = [
        r.i32().ok_or("en-tête tronqué")?,
        r.i32().ok_or("en-tête tronqué")?,
        r.i32().ok_or("en-tête tronqué")?,
        r.i32().ok_or("en-tête tronqué")?,
    ];
    // Le u16 @0x8b4 n'existe qu'à partir d'une certain version (v51 oui, v26 non).
    // Pour les anciennes versions, le script BOM commence directement à 0x8b4.
    // Détection empirique : si les 2 octets à 0x8b4 sont FF FE, c'est un BOM
    // (ancien format) ; sinon c'est le u16 (format récent).
    // NOTE v32 : le u16 @0x8b4 est présent (comme v51) MAIS le write_count de
    // liste après le script BOM est absent (comme v26). La détection old_header
    // se fait donc APRÈS le script BOM, pas avant.
    let old_header_u16 = r.b.get(r.pos) == Some(&0xFF) && r.b.get(r.pos + 1) == Some(&0xFE);
    if !old_header_u16 {
        r.u16().ok_or("en-tête tronqué")?;   // @0x8b4 (formats récents)
    }

    Ok(Entete {
        version, grille, blob, zooms, couleurs, mode_sgbd, mode_mcd, mode_uml,
        arrondi_asso, hauteur_entete, hauteur_entete_uml,
        ombre_decalage, notation,
    })
}

/// Report des réglages de l'en-tête dans le document neuf.
pub(crate) fn init_document(entete: Entete, script: ScriptLu) -> Document {
    let ScriptLu { script, params_recents } = script;
    let mut doc = Document::neuf();
    doc.grille = entete.grille;
    doc.script = script;
    doc.mode_sgbd_loo = Some(entete.mode_sgbd);
    doc.sgbd = SgbD::depuis_mode(entete.mode_sgbd).unwrap_or(SgbD::Generique);
    if let Some(params) = params_recents {
        doc.parametres_loo = Some(ParametresLoo {
            liste: params.liste,
            valeurs: params.valeurs,
            script_source: doc.script.clone(),
            sgbd_source: doc.sgbd,
        });
    }
    doc.couleurs = entete.couleurs;
    doc.mode_mcd = entete.mode_mcd;
    doc.mode_uml = entete.mode_uml;
    doc.arrondi_asso = entete.arrondi_asso;
    doc.hauteur_entete = entete.hauteur_entete;
    doc.hauteur_entete_uml = entete.hauteur_entete_uml;
    doc.ombre_decalage = entete.ombre_decalage;
    doc.notation = entete.notation;
    // Conserve le blob original pour l'écriture (évite la perte des réglages
    // non gérés : notation m_a20, couleurs héritage, hauteurs, polices…).
    doc.blob_orig = Some(entete.blob.to_vec());
    doc.zooms_orig = Some(entete.zooms);
    doc
}
