//! Interpolation de Catmull-Rom utilisée pour lisser les polylignes.

/// Interpole une courbe de Catmull-Rom passant par les points donnés
/// (rendu des polylignes de l'original : les sommets cliqués sont reliés
/// par une courbe lisse, pas par des segments droits ; l'original aplatit
/// la spline en logiciel et la trace via GDI Polyline). Avec moins de
/// 3 points, renvoie les points tels quels (segment droit).
pub fn courbe_lisse(points: &[[f32; 2]], subdivisions: usize) -> Vec<[f32; 2]> {
    let n = points.len();
    if n < 3 || subdivisions == 0 {
        return points.to_vec();
    }
    let sub = subdivisions as f32;
    // extrémités dupliquées (condition aux limites)
    let p = |i: isize| -> [f32; 2] { points[i.clamp(0, n as isize - 1) as usize] };
    let mut out = Vec::with_capacity((n - 1) * subdivisions + 1);
    out.push(points[0]);
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) = (
            p(i as isize - 1),
            p(i as isize),
            p(i as isize + 1),
            p(i as isize + 2),
        );
        for k in 1..=subdivisions {
            let t = k as f32 / sub;
            let (t2, t3) = (t * t, t * t * t);
            let mut q = [0.0f32; 2];
            for d in 0..2 {
                q[d] = 0.5 * (2.0 * p1[d]
                    + (-p0[d] + p2[d]) * t
                    + (2.0 * p0[d] - 5.0 * p1[d] + 4.0 * p2[d] - p3[d]) * t2
                    + (-p0[d] + 3.0 * p1[d] - 3.0 * p2[d] + p3[d]) * t3);
            }
            out.push(q);
        }
    }
    out
}
