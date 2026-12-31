//! Gabarits binaires du format .loo, extraits de fichiers produits par
//! Looping 4.1 original. Responsabilité : fournir les octets de référence,
//! sans logique de sérialisation. Extrait de infra/loo_write.rs le 2026-12-27.

pub(crate) const BLOB: &[u8; 2188] = include_bytes!("../loo_templates/blob.bin");
pub(crate) const BASE_ARC: &[u8; 170] = include_bytes!("../loo_templates/base_arc.bin");
pub(crate) const BASE_TEXTE: &[u8; 170] = include_bytes!("../loo_templates/base_texte.bin");
pub(crate) const BASE_ENTITE: &[u8; 170] = include_bytes!("../loo_templates/base_entite.bin");
/// Base originale du record 931 de cassure_example.loo ; Plan::push patche l'id @100.
pub(crate) const BASE_ENTITE_UML: &[u8; 170] = include_bytes!("../loo_templates/base_entite_uml.bin");
pub(crate) const BASE_RELATION: &[u8; 170] = include_bytes!("../loo_templates/base_relation.bin");
pub(crate) const BASE_HERITAGE: &[u8; 170] = include_bytes!("../loo_templates/base_heritage.bin");
pub(crate) const BASE_ARCHERITAGE: &[u8; 170] = include_bytes!("../loo_templates/base_archeritage.bin");
// Bases des illustrations, extraites de scratchpad/illus.loo (fichier sauvé par
// l'original sous Wine) ; variance limitée à l'id @+100 vérifiée sur les
// 5 records CDrawTrait et 3 CDrawFleche de l'échantillon.
pub(crate) const BASE_TRAIT: &[u8; 170] = include_bytes!("../loo_templates/base_trait.bin");
pub(crate) const BASE_FLECHE: &[u8; 170] = include_bytes!("../loo_templates/base_fleche.bin");
pub(crate) const BASE_RECTANGLE: &[u8; 170] = include_bytes!("../loo_templates/base_rectangle.bin");
pub(crate) const BASE_ELLIPSE: &[u8; 170] = include_bytes!("../loo_templates/base_ellipse.bin");
pub(crate) const BASE_CRAYON: &[u8; 170] = include_bytes!("../loo_templates/base_crayon.bin");
pub(crate) const BASE_IMAGE: &[u8; 170] = include_bytes!("../loo_templates/base_image.bin");
pub(crate) const BASE_PROF: &[u8; 170] = include_bytes!("../loo_templates/base_prof.bin");
pub(crate) const BASE_REGLE: &[u8; 170] = include_bytes!("../loo_templates/base_regle.bin");
pub(crate) const BASE_CONTRAINTE: &[u8; 170] = include_bytes!("../loo_templates/base_contrainte.bin");
pub(crate) const CARD_ELEMENT: &[u8; 240] = include_bytes!("../loo_templates/card_element.bin");
pub(crate) const ELEM_HERITAGE: &[u8; 240] = include_bytes!("../loo_templates/elem_heritage.bin");
pub(crate) const ELEM_CONTRAINTE: &[u8; 240] = include_bytes!("../loo_templates/elem_contrainte.bin");
pub(crate) const ELEM_TEXTE: &[u8] = include_bytes!("../loo_templates/elem_texte.bin");
pub(crate) const ELEM_ENTIER: &[u8] = include_bytes!("../loo_templates/elem_entier.bin");
pub(crate) const ELEM_DATE: &[u8] = include_bytes!("../loo_templates/elem_date.bin");

/// Nombre de chaînes de paramètres entre le script et la collection (version 51).
pub(crate) const NB_PARAMS: usize = 89;

#[cfg(test)]
mod tests {
    use super::{BASE_ENTITE, BASE_ENTITE_UML};

    #[test]
    fn base_uml_limitee_aux_differences_originales() {
        let differences: Vec<usize> = (0..170)
            .filter(|i| !(100..104).contains(i) && BASE_ENTITE[*i] != BASE_ENTITE_UML[*i])
            .collect();
        assert_eq!(differences, [0, 20, 24, 48, 52, 76, 80]);
        assert_eq!(BASE_ENTITE_UML[0], 2);
        for i in [20, 24, 48, 52, 76, 80] {
            assert_eq!(BASE_ENTITE_UML[i], 0);
        }
        assert_eq!(&BASE_ENTITE_UML[100..104], &931_i32.to_le_bytes());
    }
}
