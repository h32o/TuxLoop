//! Planification et construction des records .loo : écrivain little-endian,
//! assignment des ids, gabarits d'éléments et blocs de liaison.
//! Responsabilité : transformer le modèle en records binaires ordonnés.
//! Extrait de infra/loo_write.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::*;
use crate::infra::loo::reemet_element;
use super::templates::*;

/// Écrivain d'octets little-endian.
pub(crate) struct W {
    pub(crate) b: Vec<u8>,
}

impl W {
    pub(crate) fn new() -> Self { Self { b: Vec::new() } }
    pub(crate) fn u16(&mut self, v: u16) { self.b.extend_from_slice(&v.to_le_bytes()); }
    pub(crate) fn i32(&mut self, v: i32) { self.b.extend_from_slice(&v.to_le_bytes()); }
    pub(crate) fn raw(&mut self, data: &[u8]) { self.b.extend_from_slice(data); }
    /// WriteCount MFC : u16 si n < 0xFFFF, sinon 0xFFFF + u32.
    pub(crate) fn write_count(&mut self, n: usize) {
        if n < 0xFFFF {
            self.u16(n as u16);
        } else {
            self.u16(0xFFFF);
            self.i32(n as i32);
        }
    }
    /// Chaîne BOM : [FF][FE FF][compteur][UTF-16LE].
    pub(crate) fn bom(&mut self, s: &str) {
        let units: Vec<u16> = s.encode_utf16().collect();
        let n = units.len();
        self.b.push(0xFF);
        self.u16(0xFFFE);
        if n < 0xFF {
            self.b.push(n as u8);
        } else if n < 0xFFFE {
            self.b.push(0xFF);
            self.u16(n as u16);
        } else {
            self.b.push(0xFF);
            self.u16(0xFFFF);
            self.i32(n as i32);
        }
        for u in units {
            self.b.extend_from_slice(&u.to_le_bytes());
        }
    }
    /// CStringList : WriteCount + chaînes BOM.
    pub(crate) fn csl(&mut self, items: &[String]) {
        self.write_count(items.len());
        for s in items {
            self.bom(s);
        }
    }
}

/// Corps d'un record : base gabarit (id patché @+100) + extras.
fn assembler_corps(base: &[u8; 170], id: i32, extras: &[u8]) -> Vec<u8> {
    let mut corps = Vec::with_capacity(170 + extras.len());
    corps.extend_from_slice(base);
    corps[100..104].copy_from_slice(&id.to_le_bytes());
    corps.extend_from_slice(extras);
    corps
}

/// Extras (après la base CDrawObj de 170 o) d'un CDrawTexte.
#[allow(clippy::too_many_arguments)]
fn extras_texte(
    csl1: &[String],
    csl2: &[String],
    v4d8: i32,
    texte: &str,
    elements: &[u8],
    n_elements: i32,
    u4dc: u16,
    p458: i32,
    p45c: i32,
) -> Vec<u8> {
    let mut w = W::new();
    w.i32(p458);
    w.i32(p45c);
    w.csl(csl1);
    w.csl(csl2); // CStringList 2 (script SQL du slot 1 d'un héritage)
    w.i32(v4d8); // @+0x4d8 (position du slot 1 d'un héritage)
    w.bom(texte); // texte @0x5f8 (nom court du slot 0, sinon vide)
    w.i32(0);   // @0x460
    w.i32(0);
    w.i32(0);
    // Buffers 384 o = deux blocs de 192 o ; l'original met 01 au premier
    // octet de chaque bloc (vérifié sur les 114 textes de Looping1.loo).
    w.raw(&[1, 0, 0, 0]);
    w.raw(&[0u8; 188]);
    w.raw(&[1, 0, 0, 0]);
    w.raw(&[0u8; 188]);
    w.u16(u4dc);
    w.i32(n_elements);
    w.raw(elements);
    w.b
}

/// Corps complet d'un CDrawTexte de slot régénéré au chargement d'un .loo :
/// réparation d'une référence de texte manquante d'un CDrawArcContrainte
/// (défaut de l'original : « ??? » en slot 0, chaîne vide en slots 1 et 2 —
/// REA 0x140099c90 → 0x1400b3840, littéral ANSI 0x1403dd234). Construction
/// strictement identique à `push_texte` (mêmes base et extras) : les textes
/// ainsi régénérés sont octet pour octet ceux que l'original produit lui-même
/// (vérifié sur les 66 textes d'arcs de Escartefigue_MCD1_DB2_ZOS.loo).
pub(crate) fn corps_texte_slot(id: i32, csl1: &[String], u4dc: u16) -> Vec<u8> {
    assembler_corps(BASE_TEXTE, id, &extras_texte(csl1, &[], 0, "", &[], 0, u4dc, 0, 0))
}

/// Un record planifié : classe, corps et bloc de liaison.
pub(crate) struct Rec {
    pub(crate) classe: &'static str,
    pub(crate) corps: Vec<u8>,
    pub(crate) block: [i32; 6],
    /// CDrawTrait/CDrawFleche : sommet écrit dans l'extra CRattach de phase 2
    /// (u16 0 + x + y + i32 0, 14 o — forme observée dans illus.loo)
    pub(crate) sommet: Option<[i32; 2]>,
    /// CDrawArc : point de cassure écrit dans le CRattach de phase 2
    /// (u16 drapeau 0 + x + y + i32 0, 14 o — vérifié sur cassure_work.loo).
    /// None = arc normal (drapeau 1 + 12 octets nuls).
    pub(crate) arc_point: Option<[i32; 2]>,
    /// CRattach brut prioritaire, utilisé par les chaînes originales.
    pub(crate) arc_extra: Option<[u8; 14]>,
}

/// Planificateur : assigne les ids et construit les records dans l'ordre du flux.
pub(crate) struct Plan {
    pub(crate) records: Vec<Rec>,
    pub(crate) next_id: i32,
    /// ids .loo des entités / associations du modèle
    pub(crate) id_entite: Vec<(u32, i32)>,
    pub(crate) id_relation: Vec<(u32, i32)>,
    /// ids .loo des triangles d'héritage du modèle
    pub(crate) id_heritage: Vec<(u32, i32)>,
    /// Index de record et parent modèle à résoudre après `plan_associations`.
    pub(crate) uml_parents: Vec<(usize, u32)>,
    pub(crate) avertissements: Vec<String>,
}

impl Plan {
    pub(crate) fn new() -> Self {
        Self {
            records: Vec::new(),
            next_id: 1,
            id_entite: Vec::new(),
            id_relation: Vec::new(),
            id_heritage: Vec::new(),
            uml_parents: Vec::new(),
            avertissements: Vec::new(),
        }
    }
    pub(crate) fn new_id(&mut self) -> i32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    /// Corps d'un record : base gabarit (id patché @+100) + extras.
    pub(crate) fn push(&mut self, classe: &'static str, base: &[u8; 170], id: i32, extras: &[u8], block: [i32; 6]) {
        self.records.push(Rec {
            classe, corps: assembler_corps(base, id, extras), block,
            sommet: None, arc_point: None, arc_extra: None,
        });
    }

    /// Rejoue un corps original en patchant son id et ses liaisons.
    /// Retourne false sans rien émettre si le layout ne contient pas d'id.
    pub(crate) fn push_brut(
        &mut self,
        classe: &'static str,
        mut corps: Vec<u8>,
        id: i32,
        block: [i32; 6],
        sommet: Option<[i32; 2]>,
        arc_point: Option<[i32; 2]>,
        arc_extra: Option<[u8; 14]>,
    ) -> bool {
        if corps.len() < 104 {
            self.avertissements.push(format!("{classe} : corps brut sans id, ignoré"));
            return false;
        }
        corps[100..104].copy_from_slice(&id.to_le_bytes());
        self.records.push(Rec { classe, corps, block, sommet, arc_point, arc_extra });
        true
    }

    /// Texte attaché : corps CDrawTexte complet (CStringList 2 vide et
    /// position nulle — le cas courant ; voir push_texte_ex pour les slots
    /// du triangle d'héritage qui les remplissent).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn push_texte(
        &mut self,
        id: i32,
        csl1: &[String],
        elements: &[u8],
        n_elements: i32,
        u4dc: u16,
        p458: i32,
        p45c: i32,
        parent: i32,
    ) {
        self.push_texte_ex(id, csl1, &[], 0, elements, n_elements, u4dc, p458, p45c, parent);
    }

    /// Variante de push_texte avec CStringList 2 et position (@+0x4d8)
    /// renseignées — slots 0/1/2 du triangle d'héritage (nom, script SQL,
    /// position, commentaire ; boîte « Héritage » de l'original).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn push_texte_ex(
        &mut self,
        id: i32,
        csl1: &[String],
        csl2: &[String],
        v4d8: i32,
        elements: &[u8],
        n_elements: i32,
        u4dc: u16,
        p458: i32,
        p45c: i32,
        parent: i32,
    ) {
        self.push_texte_complet(
            id, csl1, csl2, v4d8, "", elements, n_elements, u4dc, p458, p45c, parent,
        );
    }

    /// Variante qui préserve aussi le BOM `texte` du slot 0 (nom court).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn push_texte_avec_texte(
        &mut self,
        id: i32,
        csl1: &[String],
        texte: &str,
        elements: &[u8],
        n_elements: i32,
        u4dc: u16,
        p458: i32,
        p45c: i32,
        parent: i32,
    ) {
        self.push_texte_complet(
            id, csl1, &[], 0, texte, elements, n_elements, u4dc, p458, p45c, parent,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn push_texte_complet(
        &mut self,
        id: i32,
        csl1: &[String],
        csl2: &[String],
        v4d8: i32,
        texte: &str,
        elements: &[u8],
        n_elements: i32,
        u4dc: u16,
        p458: i32,
        p45c: i32,
        parent: i32,
    ) {
        let extras = extras_texte(csl1, csl2, v4d8, texte, elements, n_elements, u4dc, p458, p45c);
        self.push("CDrawTexte", BASE_TEXTE, id, &extras, [0, 0, 0, 0, 0, parent]);
    }

    /// Élément CUnParametre d'une rubrique : gabarit par famille de type,
    /// nom splicé, code de type et taille patchés.
    pub(crate) fn element_rubrique(r: &Rubrique) -> Vec<u8> {
        let (gabarit, nom_gabarit, type_code, var): (&[u8], usize, i32, i32) = match r.type_r {
            TypeRubrique::TexteAsciiVariable => (ELEM_TEXTE, 3usize, 0, 1),
            TypeRubrique::TexteAsciiFixe => (ELEM_TEXTE, 3, 0, 0),
            TypeRubrique::TexteAsciiVolumineux => (ELEM_TEXTE, 3, 0, 1),
            TypeRubrique::TexteUnicodeVariable => (ELEM_TEXTE, 3, 0, 1),
            TypeRubrique::TexteUnicodeFixe => (ELEM_TEXTE, 3, 0, 0),
            TypeRubrique::Xml => (ELEM_TEXTE, 3, 0, 1),
            TypeRubrique::Entier => (ELEM_ENTIER, 7, 1, 2),
            TypeRubrique::Compteur => (ELEM_ENTIER, 7, 6, 2),
            TypeRubrique::Booleen => (ELEM_ENTIER, 7, 5, 2),
            TypeRubrique::Reel => (ELEM_ENTIER, 7, 7, 2),
            TypeRubrique::Decimal => (ELEM_ENTIER, 7, 8, 2),
            TypeRubrique::Monetaire => (ELEM_ENTIER, 7, 9, 2),
            TypeRubrique::Binaire => (ELEM_ENTIER, 7, 10, 2),
            TypeRubrique::Date => (ELEM_DATE, 9, 2, 2),
            TypeRubrique::Heure => (ELEM_DATE, 9, 4, 2),
            TypeRubrique::DateHeure => (ELEM_DATE, 9, 3, 2),
        };
        // Préservation de l'élément d'origine : réémet les 55 champs tels
        // quels en ne patchant que les champs édités (nom, identifiant,
        // NOT NULL, UNIQUE, commentaire, taille), pour ne pas perdre les
        // champs inconnus du port (dates OLE…) ni les valeurs que les
        // gabarits ne reproduisent pas. Si le type dérivé des codes stockés
        // ne correspond plus au type actuel (changement de type dans l'UI),
        // reemet_element renvoie None et on retombe sur le gabarit ci-dessous.
        if let Some(brut) = &r.element_loo {
            if let Some(el) = reemet_element(brut, r) {
                return el;
            }
        }
        // Le gabarit : [i32 flag][BOM nom (4+2×nom_gabarit)][reste…].
        // Dans le reste, les champs variables sont à offsets relatifs fixes :
        //   +0  = champ 3 (code de type), +4 = champ 4 (var), +8 = champ 5,
        //   +144 = champ 34 (taille) — indépendants de la longueur du nom.
        let debut_reste = 8 + 2 * nom_gabarit;
        let mut w = W::new();
        w.i32(if r.identifiant { 1 } else { 0 });
        w.bom(&r.nom);
        let mut reste = gabarit[debut_reste..].to_vec();
        reste[0..4].copy_from_slice(&type_code.to_le_bytes());
        reste[4..8].copy_from_slice(&var.to_le_bytes());
        if let Some(t) = r.taille {
            if r.type_r.avec_taille() {
                // texte fixe (CHAR) : la taille s'écrit au champ 31 (+132),
                // sinon au champ 34 (+144) — règle vérifiée sous Wine.
                let off = if r.type_r.est_fixe() { 132 } else { 144 };
                reste[off..off + 4].copy_from_slice(&(t as i32).to_le_bytes());
            }
        }
        // NOT NULL (champ 22, +76) et UNIQUE (champ 23, +80) : patchés dans
        // les DEUX sens car les gabarits ont des valeurs figées (ex.
        // elem_texte.bin vient de INE, clé → c22=1).
        reste[76..80].copy_from_slice(&(r.not_null as i32).to_le_bytes());
        reste[80..84].copy_from_slice(&(r.unique as i32).to_le_bytes());
        // Insertions de BOM (champs texte) : offsets calculés sur les 55 champs
        // à chaînes vides (cohérents avec les patchs +76/+144 ci-dessus).
        // Ordre DÉCROISSANT pour que chaque insertion ne décale pas les offsets
        // des suivantes : 196 = commentaire (champ 47), 32 = complément
        // (champ 11), 28 = nom logique (champ 10), 12 = collation (champ 6).
        for (off, texte) in [
            (196usize, &r.commentaire),
            (32, &r.complement),
            (28, &r.nom_logique),
            (12, &r.collation),
        ] {
            if texte.is_empty() { continue; }
            let mut wc = W::new();
            wc.bom(texte);
            let mut avec = Vec::with_capacity(reste.len() + wc.b.len());
            avec.extend_from_slice(&reste[..off]);
            avec.extend_from_slice(&wc.b);
            avec.extend_from_slice(&reste[off + 4..]); // remplace le BOM vide (4 o)
            reste = avec;
        }
        w.raw(&reste);
        w.b
    }

    /// Élément d'une étiquette de cardinalité : gabarit 240 o, code patché
    /// au champ 40 (+176) ; le champ 16 (+60) vaut 1 pour le code 0 observé.
    pub(crate) fn element_carte(code: i32) -> Vec<u8> {
        let mut el = CARD_ELEMENT.to_vec();
        let f16: i32 = if code == 0 { 1 } else { 0 };
        el[60..64].copy_from_slice(&f16.to_le_bytes());
        el[176..180].copy_from_slice(&code.to_le_bytes());
        el
    }

    /// Élément marqueur de rôle d'une chaîne d'héritage : gabarit avec
    /// champ 39 (m_d4) = 3 déjà en place ; le champ 52 (m_114, +224) vaut 1
    /// pour la chaîne du parent, 0 pour une chaîne enfant (règle de
    /// l'application originale, vérifiée sur Looping1.loo).
    pub(crate) fn element_heritage(est_parent: bool) -> Vec<u8> {
        let mut el = ELEM_HERITAGE.to_vec();
        let m114: i32 = if est_parent { 1 } else { 0 };
        el[224..228].copy_from_slice(&m114.to_le_bytes());
        el
    }

    /// Élément genre 3 (lien d'héritage) avec tous les champs du dialogue
    /// « Lien » héritage : Surtype (champ 52), Expression (champ 53, BOM),
    /// Lissage (champ 55), Afficher/Suffixer (champs 44/45, INVERSÉS),
    /// Renommer (champ 46, direct).
    /// REA 2026-12-27 : scratchpad/rea-link-fields-findings.md §3.
    pub(crate) fn element_heritage_full(props: &crate::domain::model::HeritageLienProps) -> Vec<u8> {
        // Le gabarit ELEM_HERITAGE a champ 39=3 déjà en place.
        // Offsets dans le gabarit 240 o (mêmes que CARD_ELEMENT) :
        //   champ 44 @192, 45 @196, 46 @200, 52 @224, 53 @228 (BOM), 55 @236.
        let i32_patches: Vec<(usize, i32)> = vec![
            (192, if props.afficher { 0 } else { 1 }),   // champ 44 INVERSÉ
            (196, if props.suffixer { 0 } else { 1 }),   // champ 45 INVERSÉ
            (200, if props.renommer { 1 } else { 0 }),   // champ 46 direct
            (224, if props.surtype { 1 } else { 0 }),    // champ 52 (Surtype/parent)
            (236, if props.lissage { 1 } else { 0 }),    // champ 55 (Lissage)
        ];
        let bom_patches: Vec<(usize, usize, &str)> = vec![
            (228, 4, props.expression.as_str()),          // champ 53 (BOM)
        ];
        // rebuild_element utilise CARD_ELEMENT comme base ; pour ELEM_HERITAGE
        // on doit utiliser une variante. Comme les deux gabarits ont la même
        // structure de champs (55 champs séquentiels), on peut réutiliser
        // rebuild_element avec le bon gabarit.
        Self::rebuild_element_from(ELEM_HERITAGE, &i32_patches, &bom_patches)
    }

    /// Élément portant la contrainte d'un héritage : gabarit 240 o extrait de
    /// Looping1.loo (genre d4 = 0) ; le champ 51 (m_110, +220) porte le code
    /// 0 = aucune, 1 = X, 2 = T, 3 = XT (boîte « Héritage » de l'original,
    /// vérifié sous Wine).
    pub(crate) fn element_contrainte(c: ContrainteHeritage) -> Vec<u8> {
        let mut el = ELEM_CONTRAINTE.to_vec();
        el[220..224].copy_from_slice(&code_contrainte(c).to_le_bytes());
        el
    }

    /// Élément portant le type d'une contrainte CIF (inter-associations) :
    /// même gabarit, champ 51 (m_110, +220) = code 0-4.
    /// Vérifié sur sonde Wine p9_multi.loo : 0=X, 1=T, 2=P, 3=S, 4=I.
    pub(crate) fn element_type_cif(type_code: i32) -> Vec<u8> {
        let mut el = ELEM_CONTRAINTE.to_vec();
        el[220..224].copy_from_slice(&type_code.to_le_bytes());
        el
    }

    /// Élément marqueur genre 4 d'un lien CIF (CDrawArcCif) :
    /// champ 39 (d4) = 4, champ 40 = 2 (constante), champ 51 (m110) = type,
    /// champ 52 (m114) = rôle (1=entité, 0=association), champ 55 = lissage.
    /// REA 2026-12-27 : scratchpad/rea-cif-findings.md §5.
    /// Offsets dans le gabarit 240 o : champ 39 @172, 40 @176, 51 @220, 52 @224, 55 @236.
    pub(crate) fn element_cif_marker(type_code: i32, est_entite: bool, lissage: bool) -> Vec<u8> {
        let i32_patches: Vec<(usize, i32)> = vec![
            (172, 4),                                     // champ 39 = genre 4
            (176, 2),                                     // champ 40 = 2 (constante)
            (220, type_code),                             // champ 51 = type
            (224, if est_entite { 1 } else { 0 }),       // champ 52 = rôle
            (236, if lissage { 1 } else { 0 }),          // champ 55 = lissage
        ];
        Self::rebuild_element(&i32_patches, &[])
    }

    /// Reconstruit un élément depuis le gabarit CARD_ELEMENT en remplaçant
    /// des champs BOM (taille variable) et/ou I32 (offset fixe).
    /// Layout v51 du gabarit (240 o, vérifié par parse_template.py) :
    ///   champ 21 @80 (I32), 39 @172 (I32), 40 @176 (I32),
    ///   41 @180 (BOM), 42 @184 (BOM), 43 @188 (BOM),
    ///   44 @192 (I32), 45 @196 (I32), 46 @200 (I32),
    ///   51 @220 (I32), 52 @224 (I32), 53 @228 (BOM), 55 @236 (I32).
    /// Les champs BOM vides occupent 4 o (FF FE FF 00) ; non vides 4+2×len.
    /// Pour simplifier : on reconstruit séquentiellement en copiant les
    /// segments inchangés du gabarit et en insérant les BOM remplacés.
    pub(crate) fn rebuild_element(
        i32_patches: &[(usize, i32)],
        bom_patches: &[(usize, usize, &str)],
    ) -> Vec<u8> {
        Self::rebuild_element_from(CARD_ELEMENT, i32_patches, bom_patches)
    }

    /// Variante de rebuild_element avec un gabarit explicite.
    pub(crate) fn rebuild_element_from(
        template: &[u8],
        i32_patches: &[(usize, i32)],
        bom_patches: &[(usize, usize, &str)],
    ) -> Vec<u8> {
        let mut out = Vec::with_capacity(template.len() + 64);
        let mut pos = 0;
        // Trier les patches BOM par offset
        let mut boms: Vec<(usize, usize, &str)> = bom_patches.to_vec();
        boms.sort_by_key(|(off, _, _)| *off);
        let mut i32s: Vec<(usize, i32)> = i32_patches.to_vec();
        i32s.sort_by_key(|(off, _)| *off);

        let mut bi = 0;
        let mut ii = 0;
        while pos < template.len() {
            // BOM patch à cette position ?
            if bi < boms.len() && boms[bi].0 == pos {
                let (_, tmpl_size, value) = &boms[bi];
                // Écrire le BOM remplacé
                let units: Vec<u16> = value.encode_utf16().collect();
                let n = units.len();
                out.push(0xFF);
                out.extend_from_slice(&0xFFFEu16.to_le_bytes());
                if n < 0xFF {
                    out.push(n as u8);
                } else if n < 0xFFFE {
                    out.push(0xFF);
                    out.extend_from_slice(&(n as u16).to_le_bytes());
                } else {
                    out.push(0xFF);
                    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
                    out.extend_from_slice(&(n as i32).to_le_bytes());
                }
                for u in units {
                    out.extend_from_slice(&u.to_le_bytes());
                }
                pos += tmpl_size;
                bi += 1;
                continue;
            }
            // I32 patch à cette position ?
            if ii < i32s.len() && i32s[ii].0 == pos {
                out.extend_from_slice(&i32s[ii].1.to_le_bytes());
                pos += 4;
                ii += 1;
                continue;
            }
            // Copie brute d'un octet
            out.push(template[pos]);
            pos += 1;
        }
        out
    }

    /// Élément genre 1 (cardinalité) avec tous les champs du dialogue Lien :
    /// code cardinalité (champ 40), Identifiant relatif (champ 21),
    /// Min/Max personnalisés (champs 41/42, BOM) si code=4.
    /// REA 2026-12-27 : scratchpad/rea-link-fields-findings.md §3.
    pub(crate) fn element_carte_full(
        code: i32,
        identifiant_relatif: bool,
        card_min: Option<u32>,
        card_max: Option<u32>,
        lissage: bool,
    ) -> Vec<u8> {
        let f16: i32 = if code == 0 { 1 } else { 0 };
        let i32_patches: Vec<(usize, i32)> = vec![
            (60, f16),                                    // champ 16
            (80, if identifiant_relatif { 1 } else { 0 }), // champ 21
            (176, code),                                   // champ 40
            (236, if lissage { 1 } else { 0 }),           // champ 55 (lissage cassure)
        ];
        let min_str;
        let max_str;
        let mut bom_patches: Vec<(usize, usize, &str)> = Vec::new();
        if code == 4 {
            min_str = card_min.map(|v| v.to_string()).unwrap_or_default();
            max_str = card_max.map(|v| v.to_string()).unwrap_or_default();
            bom_patches.push((180, 4, min_str.as_str()));
            bom_patches.push((184, 4, max_str.as_str()));
        }
        Self::rebuild_element(&i32_patches, &bom_patches)
    }

    /// Élément genre 2 (rôle de lien) : libellé (champ 43, BOM),
    /// Afficher (champ 44, INVERSÉ : 0=coché), Suffixer (champ 45, INVERSÉ),
    /// Renommer (champ 46, direct).
    /// REA 2026-12-27 : scratchpad/rea-link-fields-findings.md §3.
    pub(crate) fn element_role(
        libelle: &str,
        afficher: bool,
        suffixer: bool,
        renommer: bool,
    ) -> Vec<u8> {
        let i32_patches: Vec<(usize, i32)> = vec![
            (172, 2),                                      // champ 39 = genre 2 (rôle)
            (192, if afficher { 0 } else { 1 }),           // champ 44 INVERSÉ
            (196, if suffixer { 0 } else { 1 }),           // champ 45 INVERSÉ
            (200, if renommer { 1 } else { 0 }),           // champ 46 direct
        ];
        let bom_patches: Vec<(usize, usize, &str)> = vec![
            (188, 4, libelle),                             // champ 43 (BOM)
        ];
        Self::rebuild_element(&i32_patches, &bom_patches)
    }
}

/// Code .loo d'une cardinalité (inverse de Cardinalite::depuis_code).
pub(crate) fn code_cardinalite(c: Cardinalite) -> i32 {
    match c {
        Cardinalite::ZeroUn => 0,
        Cardinalite::UnUn => 1,
        Cardinalite::ZeroN => 2,
        Cardinalite::UnN => 3,
    }
}

/// Code .loo d'une contrainte d'héritage (inverse de
/// ContrainteHeritage::depuis_code) : 0 = aucune, 1 = X, 2 = T, 3 = XT.
fn code_contrainte(c: ContrainteHeritage) -> i32 {
    match c {
        ContrainteHeritage::Aucune => 0,
        ContrainteHeritage::Exclusion => 1,
        ContrainteHeritage::Totalite => 2,
        ContrainteHeritage::ExclusionTotale => 3,
    }
}
