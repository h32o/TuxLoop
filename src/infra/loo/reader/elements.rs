//! Layouts et décodage des éléments CUnParametre.
use crate::domain::model::RubriqueSqlLoo;
use super::cursor::Reader;

/// Les 55 champs d'un élément CUnParametre, dans l'ordre du flux.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum F { I32, U64, Struct, Bom }

/// Layout v51 des 55 champs (tous lus, sans gate) — utilisé par reemet_element
/// pour réécrire des éléments au format courant. Les éléments lus depuis un
/// fichier ancien (v<51) ont un brut dans l'ancien format : ils ne sont pas
/// ré-émissibles tels quels et doivent être régénérés depuis un gabarit.
pub(crate) const ELEM_FIELDS_V51: [F; 55] = [
    F::I32, F::Bom, F::I32, F::I32, F::I32, F::Bom, F::Bom, F::Bom, F::I32,
    F::Bom, F::Bom, F::Bom, F::I32, F::I32, F::I32, F::I32, F::I32, F::I32,
    F::I32, F::I32, F::I32, F::I32, F::I32, F::I32, F::Bom, F::U64, F::I32,
    F::Struct, F::Struct, F::I32, F::I32, F::I32, F::I32, F::I32, F::I32,
    F::I32, F::I32, F::I32, F::I32, F::I32, F::Bom, F::Bom, F::Bom, F::I32,
    F::I32, F::I32, F::Bom, F::Bom, F::I32, F::I32, F::I32, F::I32, F::Bom,
    F::Bom, F::I32,
];

/// Champs d'un élément CUnParametre avec leurs gates de version.
/// (type, version_min) — version_min = None signifie « toujours lu » ;
/// sinon le champ n'est lu que si version >= version_min.
/// REA de FUN_1400a6800 (Element::Serialize) : les gates sont
/// >15, >19, >39, >25, >13, >=36, >=17, >17, >=31, >=4, >=5, >=6, >=7, >=11.
pub(crate) const ELEM_FIELDS_VERSIONED: [(F, Option<i32>); 55] = [
    (F::I32, None),        // 1: flag (identifiant)
    (F::Bom, None),        // 2: nom
    (F::I32, None),        // 3: type_code
    (F::I32, None),        // 4: var
    (F::I32, Some(16)),    // 5: v>15
    (F::Bom, Some(16)),    // 6: collation, v>15
    (F::Bom, Some(16)),    // 7: v>15
    (F::Bom, Some(16)),    // 8: v>15
    (F::I32, Some(16)),    // 9: v>15
    (F::Bom, Some(16)),    // 10: nom_logique, v>15
    (F::Bom, Some(16)),    // 11: complement, v>15
    (F::Bom, Some(20)),    // 12: v>19
    (F::I32, Some(20)),    // 13: v>19
    (F::I32, Some(20)),    // 14: v>19
    (F::I32, Some(40)),    // 15: v>39
    (F::I32, Some(26)),    // 16: v>25
    (F::I32, None),        // 17
    (F::I32, None),        // 18
    (F::I32, None),        // 19
    (F::I32, None),        // 20
    (F::I32, None),        // 21
    (F::I32, None),        // 22: not_null
    (F::I32, Some(14)),    // 23: unique, v>13
    (F::I32, None),        // 24
    (F::Bom, None),        // 25
    (F::U64, None),        // 26
    (F::I32, None),        // 27
    (F::Struct, None),     // 28
    (F::Struct, None),     // 29
    (F::I32, None),        // 30
    (F::I32, None),        // 31: taille_fixe
    (F::I32, Some(36)),    // 32: v>=36 (sinon copié du champ 31)
    (F::I32, Some(36)),    // 33: v>=36 (sinon copié)
    (F::I32, Some(36)),    // 34: taille, v>=36 (sinon copié du champ 31)
    (F::I32, Some(36)),    // 35: v>=36 (sinon copié)
    (F::I32, Some(36)),    // 36: v>=36 (sinon copié)
    (F::I32, None),        // 37
    (F::I32, None),        // 38
    (F::I32, None),        // 39: d4 (genre)
    (F::I32, None),        // 40: card_code
    (F::Bom, None),        // 41
    (F::Bom, None),        // 42
    (F::Bom, None),        // 43
    (F::I32, Some(17)),    // 44: v>=17
    (F::I32, Some(18)),    // 45: v>17
    (F::I32, Some(31)),    // 46: v>=31
    (F::Bom, None),        // 47: commentaire
    (F::Bom, Some(4)),     // 48: v>=4
    (F::I32, Some(4)),     // 49: v>=4
    (F::I32, Some(5)),     // 50: v>=5
    (F::I32, Some(6)),     // 51: m110, v>=6
    (F::I32, Some(6)),     // 52: m114, v>=6
    (F::Bom, Some(6)),     // 53: v>=6
    (F::Bom, Some(7)),     // 54: v>=7
    (F::I32, Some(11)),    // 55: v>=11
];

/// Un élément (rubrique ou paramètre de cardinalité) d'un CDrawTexte.
#[derive(Default)]
pub(crate) struct ElementBrut {
    pub(crate) flag: i32,       // champ 1 : 1 = identifiant (clé primaire)
    pub(crate) nom: String,     // champ 2
    pub(crate) type_code: i32,  // champ 3
    pub(crate) var: i32,        // champ 4 : 1 = longueur variable, 0 = fixe
    pub(crate) taille: i32,     // champ 34 : taille (VARCHAR(11), VARCHAR(100)…)
    pub(crate) taille_fixe: i32, // champ 31 (mem 0x64) : taille lue pour les CHAR/NCHAR
                     // (vérifié sous Wine : country c31=2 → CHAR(2) affiché)
    pub(crate) d4: i32,         // champ 39 (m_d4) : genre — 0 rubrique, 1 cardinalité, 2 rôle lien,
                     // 3 marqueur lien héritage, 4 marqueur lien CIF
    pub(crate) card_code: i32,  // champ 40 (mem +0xd8) : code cardinalité (0=0,1 1=1,1 2=0,n 3=1,n 4=perso)
    pub(crate) m110: i32,       // champ 51 (m_110) : code de contrainte X/T/XT d'un héritage
    pub(crate) m114: i32,       // champ 52 (m_114) : marqueur parent d'une chaîne d'héritage /
                     // Surtype de l'héritage (genre 3, mem +0x114)
    pub(crate) commentaire: String, // champ 47 (mem 0xf8) : commentaire de la rubrique
    pub(crate) not_null: i32,   // champ 22 (mem 0x88) : case « NOT NULL » (sonde Wine)
    pub(crate) unique: i32,     // champ 23 (mem 0x8c) : case « UNIQUE » (sonde Wine)
    pub(crate) collation: String,   // champ 6 (mem 0x48) : collation (sonde Wine `ZZCOLL`)
    pub(crate) nom_logique: String, // champ 10 (mem 0x18) : nom logique (sonde `ZZLOGICAL`)
    pub(crate) complement: String,  // champ 11 (mem 0x118) : complément (sonde `ZZCOMP`)
    // --- Champs des dialogues Lien / Lien héritage (REA session 2026-12-27,
    // voir scratchpad/rea-link-fields-findings.md) ---
    /// Champ 21 (mem +0x84) : case « Identifiant relatif » (genre 1, direct, 1=coché).
    /// Forcé à 0 par l'original si cardinalité ≠ 1,1.
    pub(crate) identifiant_relatif: i32,
    /// Champ 41 (mem +0xe0, BOM) : Min personnalisé (genre 1, si card_code=4).
    pub(crate) card_min: String,
    /// Champ 42 (mem +0xe8, BOM) : Max personnalisé (genre 1, si card_code=4).
    pub(crate) card_max: String,
    /// Champ 43 (mem +0xf0, BOM) : libellé de rôle (genre 2).
    pub(crate) role_libelle: String,
    /// Champ 44 (mem +0x12c) : « Afficher » — INVERSÉ dans le fichier (0=coché).
    pub(crate) afficher_brut: i32,
    /// Champ 45 (mem +0x130) : « Suffixer clés étrangères » — INVERSÉ (0=coché).
    pub(crate) suffixer_brut: i32,
    /// Champ 46 (mem +0x134) : « Renommer clé étrangère » — direct (1=coché).
    pub(crate) renommer: i32,
    /// Champ 53 (mem +0x120, BOM) : expression du critère de spécialisation (genre 3).
    pub(crate) expression: String,
    /// Champ 55 (mem +0x128) : « Lissage cassure » (genre 3/4, direct).
    pub(crate) lissage: i32,
    /// Métadonnées du formateur custom, présentes seulement pour un layout
    /// v51 entièrement décodé. Les anciennes versions restent explicitement
    /// indisponibles plutôt que de recevoir des valeurs par défaut inventées.
    pub(crate) sql_loo: Option<RubriqueSqlLoo>,
    /// Sérialisation brute des 55 champs, préservée pour la réécriture
    /// (champs inconnus du port : commentaire, index, dates OLE…).
    pub(crate) brut: Vec<u8>,
}
/// Parse un élément CUnParametre (55 champs, gates de version) ;
/// renvoie None si le flux est invalide.
pub(crate) fn parse_element(r: &mut Reader, version: i32) -> Option<ElementBrut> {
    let mut e = ElementBrut::default();
    let mut sql = RubriqueSqlLoo::default();
    let debut = r.pos;
    for (i, (f, gate)) in ELEM_FIELDS_VERSIONED.iter().enumerate() {
        let champ = i + 1;
        // Gate de version : champ sauté si version < version_min.
        if let Some(vmin) = gate {
            if version < *vmin {
                // Champs 32-36 : copiés du champ 31 (taille_fixe) si v<36.
                if (32..=36).contains(&champ) {
                    if champ == 34 {
                        e.taille = e.taille_fixe;
                    }
                }
                continue;
            }
        }
        match f {
            F::I32 => {
                let v = r.i32()?;
                match champ {
                    1 => e.flag = v,
                    3 => { e.type_code = v; sql.m20 = v; }
                    4 => { e.var = v; sql.m24 = v; }
                    5 => sql.m28 = v,
                    9 => sql.m60 = v,
                    17 => sql.m2c = v,
                    18 => sql.m30 = v,
                    19 => sql.m34 = v,
                    20 => sql.m38 = v,
                    21 => e.identifiant_relatif = v,
                    22 => e.not_null = v,
                    23 => e.unique = v,
                    31 => { e.taille_fixe = v; sql.m64 = v; }
                    32 => sql.m68 = v,
                    33 => sql.m6c = v,
                    34 => { e.taille = v; sql.m70 = v; }
                    35 => sql.m74 = v,
                    36 => sql.m78 = v,
                    37 => sql.m7c = v,
                    38 => sql.m80 = v,
                    39 => e.d4 = v,
                    40 => e.card_code = v,
                    44 => e.afficher_brut = v,
                    45 => e.suffixer_brut = v,
                    46 => e.renommer = v,
                    51 => e.m110 = v,
                    52 => e.m114 = v,
                    55 => e.lissage = v,
                    _ => {}
                }
            }
            F::U64 => { r.raw(8)?; }
            F::Struct => { r.raw(12)?; }
            F::Bom => {
                let s = r.bom()?;
                match champ {
                    2 => e.nom = s,
                    6 => { e.collation = s.clone(); sql.m48 = s; }
                    7 => sql.m50 = s,
                    8 => sql.m58 = s,
                    10 => e.nom_logique = s,
                    11 => e.complement = s,
                    41 => e.card_min = s,
                    42 => e.card_max = s,
                    43 => e.role_libelle = s,
                    47 => e.commentaire = s,
                    53 => e.expression = s,
                    54 => sql.m40 = s,
                    _ => {}
                }
            }
        }
    }
    // Pour v<36, la taille (champ 34) est copiée du champ 31.
    if version < 36 {
        e.taille = e.taille_fixe;
    }
    if version == 51 {
        e.sql_loo = Some(sql);
    }
    e.brut = r.b[debut..r.pos].to_vec();
    Some(e)
}
