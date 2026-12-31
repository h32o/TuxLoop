//! Géométrie brute du propriétaire `CDrawHeritage`.
//! Responsabilité : conserver rect/rect2 et n'exposer qu'une translation pure,
//! fraîche et vérifiable ; toute autre forme retourne `None`.

use serde::{Deserialize, Serialize};
use super::entite::Entite;
use super::heritage::Heritage;
use super::heritage_semantics::HeritageSemanticsLoo;

/// Géométrie persistée d'une entité participante, capturée avec le propriétaire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeritageParticipantLoo {
    pub entite_id: u32,
    pub x: f32,
    pub y: f32,
    pub largeur: f32,
    pub hauteur_stockee: Option<i32>,
    pub nombre_rubriques: usize,
}

impl HeritageParticipantLoo {
    pub(crate) fn depuis_entite(e: &Entite) -> Self {
        Self {
            entite_id: e.id,
            x: e.x,
            y: e.y,
            largeur: e.largeur,
            hauteur_stockee: e.hauteur_stockee,
            nombre_rubriques: e.rubriques.len(),
        }
    }

    pub fn frais(&self, e: &Entite) -> bool {
        self.entite_id == e.id
            && self.x == e.x
            && self.y == e.y
            && self.largeur == e.largeur
            && self.hauteur_stockee == e.hauteur_stockee
            && self.nombre_rubriques == e.rubriques.len()
    }
}

/// Rectangles courants et translation entière qui les produit depuis la source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeritageRectsLoo {
    pub rect: [i32; 4],
    pub rect2: [i32; 4],
    pub delta: [i32; 2],
}

/// Instantané v51 des deux RECT sérialisés à `CDrawHeritage+0x41c/+0x42c`.
/// Les rectangles source restent immuables ; les rectangles courants sont
/// recalculés depuis eux et la translation exacte accumulée en `f64`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeritageRectLoo {
    pub version: i32,
    pub semantics: HeritageSemanticsLoo,
    source_rect: [i32; 4],
    source_rect2: [i32; 4],
    translation: [f64; 2],
    pub rect: [i32; 4],
    pub rect2: [i32; 4],
    #[serde(default)]
    pub participants: Vec<HeritageParticipantLoo>,
}

/// Une translation non nulle ne peut pas être rejouée avec des chaînes dont
/// certaines coordonnées absolues resteraient inchangées.
pub(crate) fn translation_heritage_invalide(h: &Heritage, chaines_relatives: bool) -> bool {
    !chaines_relatives
        && h.rect_loo.as_ref().is_some_and(|r| {
            r.translation_exacte().iter().any(|&v| v != 0.0)
        })
}

impl HeritageRectLoo {
    pub(crate) fn nouveau(
        version: i32,
        semantics: HeritageSemanticsLoo,
        rect: [i32; 4],
        rect2: [i32; 4],
        participants: Vec<HeritageParticipantLoo>,
    ) -> Self {
        Self {
            version,
            semantics,
            source_rect: rect,
            source_rect2: rect2,
            translation: [0.0, 0.0],
            rect,
            rect2,
            participants,
        }
    }

    /// Translation exacte conservée pour ne pas perdre les deltas fractionnaires
    /// entre deux gestes. Sa partie entière tronquée pilote les RECT i32.
    pub fn translation_exacte(&self) -> [f64; 2] {
        self.translation
    }

    /// Retourne les RECT seulement si la source, toute la sémantique et les
    /// huit coordonnées correspondent à une seule translation `(dx, dy)`.
    pub fn rectangles_frais(&self, h: &Heritage) -> Option<HeritageRectsLoo> {
        if h.slot1_loo.as_ref().map(|s| s.frais(h)) != Some(true)
            || self.version != 51
            || self.semantics != HeritageSemanticsLoo::depuis_heritage(h)?
        {
            return None;
        }
        let delta = quantite_translation(self.translation_exacte())?;
        let (rect, rect2) = translater_paire(
            self.source_rect,
            self.source_rect2,
            delta,
        )?;
        // Cette égalité refuse aussi bien un redimensionnement qu'une translation
        // différente entre rect1 et rect2 ou une édition directe des courants.
        if self.rect != rect || self.rect2 != rect2 {
            return None;
        }
        Some(HeritageRectsLoo { rect, rect2, delta })
    }

    /// Accumule le geste sans tronquer chaque delta. La conversion n'a lieu
    /// qu'une fois sur la translation totale, puis les deux RECT sont recalculés.
    pub(crate) fn deplacer(&mut self, dx: f32, dy: f32) -> bool {
        if !dx.is_finite() || !dy.is_finite() {
            return false;
        }
        let translation = [
            self.translation[0] + dx as f64,
            self.translation[1] + dy as f64,
        ];
        if translation == self.translation {
            return false;
        }
        let Some(delta) = quantite_translation(translation) else {
            return false;
        };
        let Some((rect, rect2)) = translater_paire(
            self.source_rect,
            self.source_rect2,
            delta,
        ) else {
            return false;
        };
        self.translation = translation;
        self.rect = rect;
        self.rect2 = rect2;
        true
    }
}

fn quantite_translation(translation: [f64; 2]) -> Option<[i32; 2]> {
    let quantite = |v: f64| -> Option<i32> {
        if !v.is_finite() {
            return None;
        }
        let tronque = v.trunc();
        if tronque < i32::MIN as f64 || tronque > i32::MAX as f64 {
            None
        } else {
            Some(tronque as i32)
        }
    };
    Some([quantite(translation[0])?, quantite(translation[1])?])
}

fn translater_paire(
    source: [i32; 4],
    source2: [i32; 4],
    delta: [i32; 2],
) -> Option<([i32; 4], [i32; 4])> {
    Some((translater_rect(source, delta)?, translater_rect(source2, delta)?))
}

fn translater_rect(source: [i32; 4], delta: [i32; 2]) -> Option<[i32; 4]> {
    let mut rect = [0; 4];
    for (i, valeur) in rect.iter_mut().enumerate() {
        let d = (if i % 2 == 0 { delta[0] } else { delta[1] }) as i64;
        *valeur = i32::try_from(source[i] as i64 + d).ok()?;
    }
    Some(rect)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuse_translation_non_finie_ou_hors_i32() {
        assert_eq!(quantite_translation([f64::NAN, 0.0]), None);
        assert_eq!(quantite_translation([f64::INFINITY, 0.0]), None);
        assert_eq!(quantite_translation([i32::MAX as f64 + 1.0, 0.0]), None);
        assert_eq!(quantite_translation([i32::MAX as f64 + 0.5, 0.0]), Some([i32::MAX, 0]));
        assert_eq!(quantite_translation([i32::MIN as f64 - 0.5, 0.0]), Some([i32::MIN, 0]));
        assert_eq!(quantite_translation([1.9, -1.9]), Some([1, -1]));
    }

    #[test]
    fn translation_est_atomique_et_verifiee() {
        let source = [i32::MAX - 1, -10, i32::MAX, 10];
        assert_eq!(translater_rect(source, [1, 0]), None);
        assert_eq!(
            translater_rect([-5, -6, 5, 6], [-2, 3]),
            Some([-7, -3, 3, 9])
        );
    }
}
