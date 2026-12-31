//! Résolution des ids modèle vers les ids .loo du plan.
//! Responsabilité : retrouver l'id fichier d'une entité ou d'une association.
//! Extraits des fermetures locales de serialize.rs le 2026-12-27 (refactoring
//! SOLID) : partagées par les passes « liens » et « illustrations ».

use super::super::plan::Plan;

/// Id .loo d'une entité à partir de son id modèle (première occurrence).
pub(crate) fn loo_entite(model_id: u32, plan: &Plan) -> Option<i32> {
    plan.id_entite.iter().find(|(m, _)| *m == model_id).map(|(_, l)| *l)
}

/// Id .loo d'une association à partir de son id modèle (première occurrence).
pub(crate) fn loo_relation(model_id: u32, plan: &Plan) -> Option<i32> {
    plan.id_relation.iter().find(|(m, _)| *m == model_id).map(|(_, l)| *l)
}
