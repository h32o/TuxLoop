//! Réémission d'un élément CUnParametre en ne patchant que les champs édités.
//! Responsabilité : préserver le flux brut inconnu tout en mettant à jour une
//! rubrique. Extrait de infra/loo.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::{Rubrique, TypeRubrique};
use super::reader::{Reader, F, ELEM_FIELDS_V51};

/// Réémet un élément CUnParametre préservé (`brut` = sérialisation des 55
/// champs lue dans le .loo) en ne patchant que les champs édités par le port :
/// 1 (identifiant), 2 (nom), 6 (collation), 10 (nom logique), 11 (complément),
/// 22 (NOT NULL), 23 (UNIQUE), 47 (commentaire) et la taille — champ 31 pour
/// un texte fixe (CHAR/NCHAR), champ 34 sinon (VARCHAR) ; règles vérifiées
/// sous Wine. Tous les autres champs — y compris les codes 3/4 — sont recopiés
/// à l'identique, pour préserver les champs inconnus du port (dates OLE…) et
/// les valeurs que les gabarits ne reproduisent pas (ex. champ 4 = 1 sur une
/// rubrique entière non clé, alors que le gabarit écrit 2). Renvoie None si le
/// type dérivé des codes stockés ne correspond plus à `rub.type_r` —
/// changement de type dans l'UI : l'appelant régénère alors depuis un
/// gabarit — ou si le flux est invalide.
pub fn reemet_element(brut: &[u8], rub: &Rubrique) -> Option<Vec<u8>> {
    fn push_i32(out: &mut Vec<u8>, v: i32) { out.extend_from_slice(&v.to_le_bytes()); }
    fn push_bom(out: &mut Vec<u8>, s: &str) {
        // miroir de W::bom (loo_write.rs) : [FF][FE FF][compteur MFC][UTF-16LE]
        let units: Vec<u16> = s.encode_utf16().collect();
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
            push_i32(out, n as i32);
        }
        for u in units {
            out.extend_from_slice(&u.to_le_bytes());
        }
    }

    let flag = if rub.identifiant { 1 } else { 0 };
    let taille = if rub.type_r.avec_taille() { rub.taille.map(|t| t as i32) } else { None };
    let taille_champ31 = rub.type_r.est_fixe();

    // passe 1 : lire les codes stockés (champs 3, 4, 31, 34) et valider le flux
    let mut lec = Reader::new(brut);
    let mut c3 = 0;
    let mut c4 = 0;
    let mut c31 = 0;
    let mut c34 = 0;
    for (i, f) in ELEM_FIELDS_V51.iter().enumerate() {
        let champ = i + 1;
        match f {
            F::I32 => {
                let v = lec.i32()?;
                match champ {
                    3 => c3 = v,
                    4 => c4 = v,
                    31 => c31 = v,
                    34 => c34 = v,
                    _ => {}
                }
            }
            F::U64 => { lec.raw(8)?; }
            F::Struct => { lec.raw(12)?; }
            F::Bom => { lec.bom()?; }
        }
    }
    if lec.pos != brut.len() { return None; }
    // le type dérivé des codes stockés doit correspondre au type actuel,
    // sinon l'utilisateur a changé le type → régénération par gabarit
    // (même règle de lecture de la taille qu'à la parsing : champ 31 pour un
    // texte fixe, champ 34 sinon)
    let taille_lue = if c3 == 0 && c4 == 0 { c31 } else { c34 };
    if TypeRubrique::depuis_codes(c3, c4, taille_lue).0 != rub.type_r { return None; }

    // passe 2 : réémettre en patchant les champs édités
    let mut lec = Reader::new(brut);
    let mut out: Vec<u8> = Vec::with_capacity(
        brut.len() + 2 * rub.nom.len() + 2 * rub.commentaire.len() + 8,
    );
    for (i, f) in ELEM_FIELDS_V51.iter().enumerate() {
        let champ = i + 1;
        match f {
            F::I32 => {
                let v = lec.i32()?;
                let patch = match champ {
                    1 => Some(flag),
                    22 => Some(rub.not_null as i32),
                    23 => Some(rub.unique as i32),
                    31 if taille_champ31 => taille,
                    34 if !taille_champ31 => taille,
                    _ => None,
                };
                push_i32(&mut out, patch.unwrap_or(v));
            }
            F::U64 => {
                let v = lec.raw(8)?;
                out.extend_from_slice(v);
            }
            F::Struct => {
                let v = lec.raw(12)?;
                out.extend_from_slice(v);
            }
            F::Bom => {
                let debut_champ = lec.pos;
                lec.bom()?;
                match champ {
                    2 => push_bom(&mut out, &rub.nom),
                    6 => push_bom(&mut out, &rub.collation),
                    10 => push_bom(&mut out, &rub.nom_logique),
                    11 => push_bom(&mut out, &rub.complement),
                    47 => push_bom(&mut out, &rub.commentaire),
                    _ => {
                        // copie brute : préserve même les compteurs non canoniques
                        out.extend_from_slice(&brut[debut_champ..lec.pos]);
                    }
                }
            }
        }
    }
    Some(out)
}

/// Localise les champs 28/29 en parcourant tout le layout v51. Les chaînes BOM
/// de longueur variable interdisent des offsets fixes dans le flux source.
fn spans_dates_v51(brut: &[u8]) -> Option<[std::ops::Range<usize>; 2]> {
    let mut lec = Reader::new(brut);
    let mut spans: [Option<std::ops::Range<usize>>; 2] = [None, None];
    for (i, f) in ELEM_FIELDS_V51.iter().enumerate() {
        let champ = i + 1;
        let debut = lec.pos;
        match f {
            F::I32 => { lec.i32()?; }
            F::U64 => { lec.raw(8)?; }
            F::Struct => { lec.raw(12)?; }
            F::Bom => { lec.bom()?; }
        }
        if champ == 28 || champ == 29 {
            if *f != F::Struct || lec.pos - debut != 12 {
                return None;
            }
            spans[champ - 28] = Some(debut..lec.pos);
        }
    }
    if lec.pos != brut.len() {
        return None;
    }
    Some([spans[0].clone()?, spans[1].clone()?])
}

/// Extrait les deux structs OLE sans modifier le flux. Tout layout incomplet,
/// ambigu ou suivi d'octets parasite renvoie None.
pub(crate) fn extraire_dates_v51(brut: &[u8]) -> Option<[u8; 24]> {
    let spans = spans_dates_v51(brut)?;
    let mut dates = [0u8; 24];
    dates[..12].copy_from_slice(brut.get(spans[0].clone())?);
    dates[12..].copy_from_slice(brut.get(spans[1].clone())?);
    Some(dates)
}

/// Patche les deux champs seulement après validation complète des deux spans :
/// aucune écriture partielle n'est possible sur un gabarit invalide.
pub(crate) fn patcher_dates_v51(brut: &mut [u8], dates: &[u8; 24]) -> bool {
    let Some(spans) = spans_dates_v51(brut) else {
        return false;
    };
    if spans.iter().any(|s| s.end - s.start != 12) {
        return false;
    }
    brut[spans[0].clone()].copy_from_slice(&dates[..12]);
    brut[spans[1].clone()].copy_from_slice(&dates[12..]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_bom(out: &mut Vec<u8>, texte: &str) {
        out.extend_from_slice(&[0xFF, 0xFE, 0xFF]);
        out.push(texte.encode_utf16().count() as u8);
        for unite in texte.encode_utf16() {
            out.extend_from_slice(&unite.to_le_bytes());
        }
    }

    fn element(nom: &str) -> Vec<u8> {
        let mut out = Vec::new();
        for (i, f) in ELEM_FIELDS_V51.iter().enumerate() {
            let champ = i + 1;
            match f {
                F::I32 => out.extend_from_slice(&(champ as i32).to_le_bytes()),
                F::U64 => out.extend_from_slice(&[0x66; 8]),
                F::Struct => {
                    let valeur = match champ {
                        28 => 0x28u8,
                        29 => 0x29u8,
                        _ => 0x11u8,
                    };
                    out.extend_from_slice(&[valeur; 12]);
                }
                F::Bom => push_bom(&mut out, if champ == 2 { nom } else { "" }),
            }
        }
        out
    }

    #[test]
    fn dates_suivent_les_bom_variables_et_le_patch_ne_touche_que_les_deux_spans() {
        let court = element("");
        let long = element("LONG");
        assert_eq!(long.len(), court.len() + 8);
        let spans_court = spans_dates_v51(&court).unwrap();
        let spans_long = spans_dates_v51(&long).unwrap();
        assert_eq!(spans_long[0].start, spans_court[0].start + 8);
        assert_eq!(spans_long[1].start, spans_court[1].start + 8);

        let dates = extraire_dates_v51(&long).unwrap();
        assert_eq!(&dates[..12], &[0x28; 12]);
        assert_eq!(&dates[12..], &[0x29; 12]);

        let mut cible = element("cible");
        let avant = cible.clone();
        let spans = spans_dates_v51(&avant).unwrap();
        assert!(patcher_dates_v51(&mut cible, &dates));
        assert_eq!(extraire_dates_v51(&cible), Some(dates));
        for (i, (apres, original)) in cible.iter().zip(&avant).enumerate() {
            if !spans.iter().any(|s| s.contains(&i)) {
                assert_eq!(apres, original, "octet hors champs 28/29 modifié @ {i}");
            }
        }
    }

    fn verifie_echec_sans_ecriture(mut brut: Vec<u8>) {
        let avant = brut.clone();
        assert!(extraire_dates_v51(&brut).is_none());
        assert!(!patcher_dates_v51(&mut brut, &[0xAB; 24]));
        assert_eq!(brut, avant, "échec avec écriture partielle");
    }

    #[test]
    fn layout_tronque_ou_avec_octets_parasites_echoue_sans_ecriture() {
        let mut tronque = element("");
        tronque.pop();
        verifie_echec_sans_ecriture(tronque);

        let mut parasite = element("");
        parasite.push(0);
        verifie_echec_sans_ecriture(parasite);
    }
}
