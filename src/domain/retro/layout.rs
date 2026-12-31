//! Placement déterministe des entités et associations par forces.
//! Extrait de domain/retro.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::Document;

/// Layout par forces : repulsion entre tous les nœuds, attraction le long
/// des liens. Itérations fixes pour un résultat déterministe.
pub(crate) fn layout_par_forces(doc: &mut Document) {
    let n_ent = doc.entites.len();
    let n_asso = doc.associations.len();
    if n_ent == 0 {
        return;
    }
    let n = n_ent + n_asso;
    // Positions initiales : cercle
    let mut pos: Vec<[f32; 2]> = Vec::with_capacity(n);
    for i in 0..n {
        let angle = 2.0 * std::f32::consts::PI * i as f32 / n as f32;
        pos.push([400.0 + 300.0 * angle.cos(), 300.0 + 300.0 * angle.sin()]);
    }
    // Arêtes : liens entité↔association
    let mut aretes: Vec<(usize, usize)> = Vec::new();
    for lien in &doc.liens {
        let ei = doc.entites.iter().position(|e| e.id == lien.entite_id);
        let ai = doc.associations.iter().position(|a| a.id == lien.association_id);
        if let (Some(e), Some(a)) = (ei, ai) {
            aretes.push((e, n_ent + a));
        }
    }
    // Paramètres
    let k = (600.0 * 600.0 / n.max(1) as f32).sqrt(); // distance idéale
    let iterations = 200;
    let mut temperature = 80.0f32;

    for _ in 0..iterations {
        let mut forces = vec![[0.0f32; 2]; n];
        // Repulsion entre toutes les paires
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i][0] - pos[j][0];
                let dy = pos[i][1] - pos[j][1];
                let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                let force = k * k / dist;
                let fx = dx / dist * force;
                let fy = dy / dist * force;
                forces[i][0] += fx;
                forces[i][1] += fy;
                forces[j][0] -= fx;
                forces[j][1] -= fy;
            }
        }
        // Attraction le long des arêtes
        for &(a, b) in &aretes {
            let dx = pos[a][0] - pos[b][0];
            let dy = pos[a][1] - pos[b][1];
            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
            let force = dist * dist / k;
            let fx = dx / dist * force;
            let fy = dy / dist * force;
            forces[a][0] -= fx;
            forces[a][1] -= fy;
            forces[b][0] += fx;
            forces[b][1] += fy;
        }
        // Applique les forces avec refroidissement
        for i in 0..n {
            let fx = forces[i][0];
            let fy = forces[i][1];
            let fdist = (fx * fx + fy * fy).sqrt().max(0.01);
            let limited = fdist.min(temperature);
            pos[i][0] += fx / fdist * limited;
            pos[i][1] += fy / fdist * limited;
        }
        temperature *= 0.95;
    }
    // Recentre et applique les positions
    let min_x = pos.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    let min_y = pos.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    for (i, e) in doc.entites.iter_mut().enumerate() {
        e.x = pos[i][0] - min_x + 50.0;
        e.y = pos[i][1] - min_y + 50.0;
    }
    for (i, a) in doc.associations.iter_mut().enumerate() {
        a.x = pos[n_ent + i][0] - min_x + 50.0;
        a.y = pos[n_ent + i][1] - min_y + 50.0;
    }
}
