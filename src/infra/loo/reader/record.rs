//! Records bruts de la collection MFC et décodage de leur corps.
use super::cursor::Reader;
use super::elements::{ElementBrut, parse_element};

/// Un record de la collection, avec son bloc de liaison.
pub(crate) struct Record {
    pub(crate) classe: String,
    pub(crate) id: i32,
    /// Version du format et corps de phase 1 exact, pour la préservation
    /// des chaînes d'arcs d'héritage avec remappage des ids.
    pub(crate) version: i32,
    pub(crate) corps_brut: Vec<u8>,
    /// rect (l, t, r, b) d'une entité ou du 1er rect d'un héritage
    pub(crate) rect: [i32; 4],
    /// Drapeaux u16 précédant le rect d'un CDrawEntite/CDrawEntiteUML.
    pub(crate) entite_flags: u16,
    /// les 10 i32 d'une CDrawRelation
    pub(crate) relation_vals: [i32; 10],
    /// 2e rect d'un CDrawHeritage
    pub(crate) heritage_r2: [i32; 4],
    /// i32 trailing d'un CDrawHeritage (@+0x418, case « migration des rubriques »,
    /// lu seulement si version ≥ 51 — vérifié dans le désassemblage de Serialize)
    pub(crate) heritage_migration: i32,
    /// CDrawTexte : position propre (0,0 = ancré au parent)
    pub(crate) p458: i32,
    pub(crate) p45c: i32,
    pub(crate) csl1: Vec<String>,
    /// CStringList 2 (script SQL du texte slot 1 d'un héritage)
    pub(crate) csl2: Vec<String>,
    /// i32 @+0x4d8 (position du texte slot 1 d'un héritage)
    pub(crate) v4d8: i32,
    pub(crate) texte: String,
    pub(crate) u4dc: u16,
    pub(crate) elements: Vec<ElementBrut>,
    /// bloc de liaison : 6 ids d'objets référencés
    pub(crate) block: [i32; 6],
    /// famille d'arcs (bloc de 38 o au lieu de 24)
    pub(crate) is_arc: bool,
    /// CDrawTrait/CDrawFleche : sommet de la polyligne, lu dans l'extra
    /// CRattach de phase 2 (u16 + x + y + i32 0, 14 o)
    pub(crate) sommet: Option<[i32; 2]>,
    /// CDrawArc : point de cassure (drapeau=0 dans le CRattach de phase 2),
    /// coordonnées (x,y) du pli. None pour les arcs normaux (drapeau=1).
    pub(crate) arc_point: Option<[i32; 2]>,
    /// CRattach complet de 14 octets, y compris les sentinelles des arcs UML.
    pub(crate) arc_extra: Option<[u8; 14]>,
    /// CDrawCrayon : origine du tracé et points relatifs (phase 1)
    pub(crate) crayon_origine: [i32; 2],
    pub(crate) crayon_points: Vec<[i32; 2]>,
    /// CDrawImage : chemin du fichier image (seul le chemin est stocké,
    /// pas les données — vérifié par REA sur sonde Wine minimale)
    pub(crate) image_chemin: String,
    /// CDrawImage : 4×i32 de style (@+0x3a8..+0x3b4, version ≥ 46)
    pub(crate) image_style: [i32; 4],
    /// CDrawImage : i32 @+0x3c0 (version ≥ 47)
    pub(crate) image_v3c0: i32,
    /// CDrawImage : 2×i32 conditionnels (@+0x39c, +0x3a4, si doc+0x186c ≠ 0)
    pub(crate) image_cond: [i32; 2],
    /// CDrawImage : présence des champs conditionnels (doc+0x186c)
    pub(crate) image_a_cond: bool,
    /// CDrawProf : point d'ancrage (2×i32 @+0x3b0)
    pub(crate) prof_point: [i32; 2],
    /// CDrawProf : style1 (@+0x3b8) — sélectionne l'image (0=prof.png, 1=prof2.png)
    /// et le côté de départ de la flèche (0=gauche, 1=droite).
    /// REA 2026-12-27 : scratchpad/rea-prof-findings.md.
    pub(crate) prof_style1: i32,
    /// CDrawRegle/CDrawContrainte : 3×i32 de style après le rect
    pub(crate) style3: [i32; 3],
    /// CDrawTitre : flags u16 (@+0x390), lus avant le rect
    pub(crate) titre_flags: u16,
    /// CDrawTitre : 8×i32 de style (@+0x3a4..+0x3c0) — contour, fond, alignement
    pub(crate) titre_style: [i32; 8],
    /// CDrawContrainte : RECT sérialisé 4×i32 (@+0x3e4) = left, top, right, bottom
    pub(crate) contrainte_rect: [i32; 4],
    /// CDrawCif : rect englobant 4×i32 (@+0x39c) = centre ± (30,20)
    pub(crate) cif_rect: [i32; 4],
    /// CDrawCif : drapeau @+0x3ac (=1 observé)
    pub(crate) cif_flag3ac: i32,
    /// CDrawCif : drapeau @+0x3b0 (=0 observé, lu si version > 20)
    pub(crate) cif_flag3b0: i32,
}

impl Record {
    pub(crate) fn new(classe: String, id: i32) -> Self {
        Self {
            classe, id,
            version: 0,
            corps_brut: Vec::new(),
            rect: [0; 4],
            entite_flags: 0,
            relation_vals: [0; 10],
            heritage_r2: [0; 4],
            heritage_migration: 0,
            p458: 0, p45c: 0,
            csl1: Vec::new(),
            csl2: Vec::new(),
            v4d8: 0,
            texte: String::new(),
            u4dc: 0,
            elements: Vec::new(),
            block: [0; 6],
            is_arc: false,
            sommet: None,
            arc_point: None,
            arc_extra: None,
            crayon_origine: [0; 2],
            crayon_points: Vec::new(),
            image_chemin: String::new(),
            image_style: [0; 4],
            image_v3c0: 0,
            image_cond: [0; 2],
            image_a_cond: false,
            prof_point: [0; 2],
            prof_style1: 0,
            style3: [0; 3],
            titre_flags: 0,
            titre_style: [0; 8],
            contrainte_rect: [0; 4],
            cif_rect: [0; 4],
            cif_flag3ac: 0,
            cif_flag3b0: 0,
        }
    }
}

/// Familles d'arcs (partagent le même Serialize et le bloc de 38 octets).
pub fn est_arc(classe: &str) -> bool {
    matches!(classe,
        "CDrawArc" | "CDrawArcHeritage" | "CDrawArcHeritageUML" | "CDrawArcCif"
        | "CDrawArcContrainte" | "CDrawArcRegle" | "CDrawArcObjetLibre")
}
/// Parse le corps d'un record (après le tag) ; renvoie le record et la fin du corps.
/// La taille de la base CDrawObj et les champs optionnels dépendent de la version
/// du format (REA de CDrawObj::Serialize et des Serialize de chaque sous-classe).
pub(crate) fn parse_corps(r: &mut Reader, classe: &str, avertissements: &mut Vec<String>) -> Option<Record> {
    let version = r.version;
    let debut_corps = r.pos;
    // Taille de la base CDrawObj selon la version (REA decomp_CDrawObj_Serialize) :
    //   >= 45 : 170 o (layout v51 complet)
    //   >= 34 : 166 o (skip i32 final @0x338)
    //   >= 23 : 124 o (skip 3×u16 + 3 blocs LOGFONT ~42 o supplémentaires)
    //   >= 7  :  60 o (skip 4×u16 + 4 blocs rectangle/couleur ~64 o)
    //   <  7  :  58 o (premier champ u16 au lieu de u32)
    let base_size = if version >= 45 {
        170usize
    } else if version >= 34 {
        166usize
    } else if version >= 23 {
        124usize
    } else if version >= 7 {
        60usize
    } else {
        58usize
    };
    let base = r.raw(base_size)?;
    // L'ID est à l'offset 100 dans toutes les versions (vérifié empiriquement
    // sur v26 et v51). Pour les bases < 104 o, l'ID n'est pas présent.
    let id = if base_size > 103 {
        i32::from_le_bytes([base[100], base[101], base[102], base[103]])
    } else {
        0
    };
    let mut rec = Record::new(classe.to_string(), id);
    rec.is_arc = est_arc(classe);

    if classe == "CDrawEntite" || classe == "CDrawEntiteUML" {
        // Extra : u16 flags + rect 4×i32 — présent dans toutes les versions
        // (REA decomp_Entite_Serialize : pas de check de version sur ces champs)
        rec.entite_flags = r.u16()?;
        for k in 0..4 { rec.rect[k] = r.i32()?; }
    } else if classe == "CDrawRelation" {
        // REA decomp_Relation_Serialize (FUN_1400ddba0) :
        //   8 o @0x390 (x,y) + i32 @0x398 (larg) + i32 @0x3a0 (haut)
        //   + 8 o @0x3a4 (v>=3) + i32 @0x3ac (v>24)
        //   + i32 @0x39c + 2×i32 + BOM (v>29)
        // v51 : 10×i32 + BOM. v26 : 7×i32 = 28 o, pas de BOM.
        // Seul v[0..4] (x, y, largeur, hauteur) est exploité à l'assemblage.
        if version >= 30 {
            for k in 0..10 { rec.relation_vals[k] = r.i32()?; }
            r.bom()?;
        } else if version >= 3 {
            // v3-29 : 6×i32 + (i32 si v>24) = 24 ou 28 o, pas de BOM.
            for k in 0..6 { rec.relation_vals[k] = r.i32()?; }
            if version > 24 {
                rec.relation_vals[6] = r.i32()?;
            }
        } else {
            // v<3 : 8 o @0x390 + 2×i32, pas de bloc @0x3a4.
            for k in 0..4 { rec.relation_vals[k] = r.i32()?; }
        }
    } else if est_arc(classe) {
        // REA decomp_CDrawArc_Serialize : les 3×i32 + BOM ne sont lus que si
        // version > 38 (0x26). Pour v26 et antérieur, pas d'extra du tout.
        if version > 38 {
            r.i32()?; r.i32()?; r.i32()?;
            r.bom()?;
        }
    } else if classe == "CDrawHeritage" {
        // REA decomp_Heritage_Serialize : gate à version > 50 (0x32).
        // REA decomp_Heritage_Serialize (FUN_1400cf940) :
        //   u16 (skip) + 16 o rect @0x41c + 16 o rect2 @0x42c
        //   + i32 @0x418 (v>50) + 4×i32 si doc+0x186c != 0.
        // v51 : 38 o. v26 : 34 o (pas de migration, doc+0x186c = 0).
        // Vérifié empiriquement sur mcd.Loo v26 : rect=(3728,969,3788,999).
        r.u16()?;
        for k in 0..4 { rec.rect[k] = r.i32()?; }
        for k in 0..4 { rec.heritage_r2[k] = r.i32()?; }
        if version > 50 {
            rec.heritage_migration = r.i32()?;
        }
    } else if classe == "CDrawTexte" {
        // REA decomp_CDrawTexte_Serialize : gates de version :
        //   > 13 (0x0d) : csl2 + v4d8 lus
        //   > 15 (0x0f) : texte (BOM) lu
        //   > 41 (0x29) : 3×i32 (@0x460 + 2 locaux) lus
        // Les buffers (384 o), u16 et éléments sont inconditionnels.
        rec.p458 = r.i32()?;
        rec.p45c = r.i32()?;
        rec.csl1 = r.csl()?;
        if version > 13 {
            rec.csl2 = r.csl()?;
            rec.v4d8 = r.i32()?;
        }
        if version > 15 {
            rec.texte = r.bom()?;
        }
        if version > 41 {
            r.i32()?; // @0x460
            r.i32()?; r.i32()?; // constantes 0
        }
        r.raw(384)?; // buffers (100+92+100+92)
        rec.u4dc = r.u16()?;
        let n = r.i32()?.max(0) as usize;
        if n > 1000000 { return None; } // garde-fou
        // REA decomp_Element_Serialize (FUN_1400a6800) : format version-dépendant
        // avec gates à >13, >15, >19, >25, >39, >=36, >=17, >17, >=31, >=4..11.
        // Parse exact pour toutes les versions (validé empiriquement sur v26 :
        // élément de 214 octets, correspond au octet près).
        for _ in 0..n {
            rec.elements.push(parse_element(r, version)?);
        }
    } else if classe == "CDrawTrait" || classe == "CDrawFleche" {
        // 5×i32 de style (mem +0x3a8..+0x3b8 ; (1,0,0,0,0) observé) — la
        // géométrie n'est PAS ici : chaque record est un sommet de polyligne,
        // lu dans l'extra CRattach du bloc de liaison (phase 2).
        for _ in 0..5 { r.i32()?; }
    } else if classe == "CDrawRectangle" {
        r.u16()?; // constante 0 observée
        for k in 0..4 { rec.rect[k] = r.i32()?; } // rect (l, t, r, b)
        for _ in 0..6 { r.i32()?; } // style : (1,0,0,0,-largeur plume,couleur) observé
    } else if classe == "CDrawEllipse" {
        r.u16()?; // constante 0 observée
        for k in 0..4 { rec.rect[k] = r.i32()?; }
        for _ in 0..5 { r.i32()?; } // style : (1,0,0,largeur plume,couleur) observé
    } else if classe == "CDrawCrayon" {
        for _ in 0..3 { r.i32()?; } // (0,1,0) observé
        rec.crayon_origine[0] = r.i32()?;
        rec.crayon_origine[1] = r.i32()?;
        let n = r.i32()?.max(0) as usize;
        if n > 10000000 { return None; } // garde-fou (fichiers volumineux : limite haute)
        // points RELATIFS à l'origine (vérifié pixel par pixel sous Wine)
        for _ in 0..n {
            let x = r.i32()?;
            let y = r.i32()?;
            rec.crayon_points.push([x, y]);
        }
    } else if classe == "CDrawImage" {
        // Format décodé par REA sur sonde Wine minimale (p9_min.loo, 142 o) :
        // u16 0 + rect 4×i32 + BOM chemin + 4×i32 style + BOM chaîne + i32.
        // L'image n'est PAS embarquée : seul le chemin du fichier est stocké.
        // Les 2×i32 conditionnels (@+0x39c/+0x3a4, si doc+0x186c ≠ 0 à la
        // sauvegarde) ne sont PAS lus ici : doc+0x186c vaut 0 au chargement
        // (cas de la sonde minimale). Les fichiers avec ces champs provoqueront
        // une désynchronisation — limitation connue, à traiter si besoin.
        r.u16()?; // constante 0
        for k in 0..4 { rec.rect[k] = r.i32()?; } // rect (l, t, r, b)
        rec.image_chemin = r.bom()?;
        for k in 0..4 { rec.image_style[k] = r.i32()?; } // @+0x3a8..+0x3b4
        let _s3b8 = r.bom()?; // @+0x3b8 (vide observé)
        rec.image_v3c0 = r.i32()?; // @+0x3c0
    } else if classe == "CDrawProf" {
        // Format REA sur sonde Wine (p9_multi.loo) : 34 o d'extra.
        // u16 0 + rect 4×i32 (@+0x390) + point 2×i32 (@+0x3b0) +
        // style1 i32 (@+0x3b8) + style2 i32 (@+0x3bc, si version ≥ 27).
        // style1 sélectionne l'image (0=prof.png/rsrc327, 1=prof2.png/rsrc328)
        // et le côté de départ de la flèche (0=gauche, 1=droite).
        // REA 2026-12-27 : scratchpad/rea-prof-findings.md.
        r.u16()?; // constante 0
        for k in 0..4 { rec.rect[k] = r.i32()?; }
        rec.prof_point[0] = r.i32()?;
        rec.prof_point[1] = r.i32()?;
        rec.prof_style1 = r.i32()?; // style1 (@+0x3b8)
        if version >= 27 {
            r.i32()?; // style2 (@+0x3bc)
        }
    } else if classe == "CDrawRegle" {
        // Format REA (désassemblage 0x1400d8710 + sonde Wine) : 30 o.
        // u16 flag + rect 4×i32 (@+0x390) + 3×i32 (@+0x3a0/3a4/3a8).
        r.u16()?; // flag : 1 si +0x3ac==0 sinon 0
        for k in 0..4 { rec.rect[k] = r.i32()?; } // rect (l, t, r, b)
        for k in 0..3 { rec.style3[k] = r.i32()?; }
    } else if classe == "CDrawTitre" {
        // Format REA (désassemblage 0x1400ef320 + sonde Wine p9_titre.loo) : 50 o.
        // u16 flags (@+0x390) + rect 4×i32 (@+0x394) + 8×i32 (@+0x3a4..+0x3c0).
        // Le texte du titre est dans les CDrawTexte attachés (block[0..3]).
        // Observé : flags=6, rect=(470,360,569,382), style=(1,0,1,5,0xC0C0C0,1,1,1).
        rec.titre_flags = r.u16()?;
        for k in 0..4 { rec.rect[k] = r.i32()?; } // rect (l, t, r, b)
        for k in 0..8 { rec.titre_style[k] = r.i32()?; } // style (contour, fond, alignement)
    } else if classe == "CDrawContrainte" {
        // Format REA (désassemblage 0x1400bd8b0 + sonde Wine p9_multi.loo) : 30 o.
        // u16 + position 2×i32 (@+0x3d8) + i32 RAYON (@+0x3e0)
        // + RECT 4×i32 (@+0x3e4) = left, top, right, bottom.
        // Le TYPE de contrainte (X/T/P/S/I) n'est PAS ici : il est stocké dans
        // l'élément (champ 51/m110) du CDrawTexte slot 1 attaché (block[1]).
        // Vérifié sur sonde Wine : X=0, T=1, P=2, S=3, I=4 dans m110 du slot 1.
        r.u16()?; // constante 0
        rec.rect[0] = r.i32()?; // position x (@+0x3d8)
        rec.rect[1] = r.i32()?; // position y (@+0x3d8+4)
        rec.style3[0] = r.i32()?; // RAYON du cercle (@+0x3e0) — pas le type !
        for k in 0..4 { rec.contrainte_rect[k] = r.i32()?; }
    } else if classe == "CDrawCif" {
        // Format REA (désassemblage 0x1400b8b00 + mcd_ligue_football.loo) : 38 o.
        // u16 + centre 2×i32 (@+0x390) + rayon i32 (@+0x398, =20) +
        // rect 4×i32 (@+0x39c) + flag i32 (@+0x3ac, =1) + flag i32 (@+0x3b0, =0,
        // lu seulement si version > 20).
        // Le TYPE de CIF (X/T/P/S/I) est dans le champ 51 (m110) de l'élément
        // genre 0 du CDrawTexte slot 1 attaché (block[1]) — même mécanisme que
        // CDrawContrainte. REA 2026-12-27 : scratchpad/rea-cif-findings.md.
        r.u16()?; // constante 0
        rec.rect[0] = r.i32()?; // centre x (@+0x390)
        rec.rect[1] = r.i32()?; // centre y (@+0x394)
        rec.style3[0] = r.i32()?; // RAYON (@+0x398, =20 constant)
        // rect englobant 4×i32 (@+0x39c) = centre ± (30,20)
        rec.cif_rect = [
            r.i32()?, r.i32()?, r.i32()?, r.i32()?,
        ];
        rec.cif_flag3ac = r.i32()?; // @+0x3ac (=1)
        if version > 20 {
            rec.cif_flag3b0 = r.i32()?; // @+0x3b0 (=0)
        }
    } else {
        avertissements.push(format!("classe non décodée : {classe}"));
        return None;
    }
    rec.version = version;
    rec.corps_brut = r.b[debut_corps..r.pos].to_vec();
    Some(rec)
}
