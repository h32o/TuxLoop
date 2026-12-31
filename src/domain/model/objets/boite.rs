//! Boîte englobante en coordonnées document : type géométrique pur.

/// Boîte englobante en coordonnées document (x, y, largeur, hauteur).
/// Type pur : le domaine ne dépend pas d'egui.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Boite {
    pub x: f32,
    pub y: f32,
    pub l: f32,
    pub h: f32,
}

impl Boite {
    pub fn centre(&self) -> [f32; 2] {
        [self.x + self.l / 2.0, self.y + self.h / 2.0]
    }
    /// Agrandit la boîte pour englober `b`
    pub fn englobe(&mut self, b: &Boite) {
        let x0 = self.x.min(b.x);
        let y0 = self.y.min(b.y);
        let x1 = (self.x + self.l).max(b.x + b.l);
        let y1 = (self.y + self.h).max(b.y + b.h);
        self.x = x0;
        self.y = y0;
        self.l = x1 - x0;
        self.h = y1 - y0;
    }
}

pub(crate) fn englobe_opt(acc: &mut Option<Boite>, b: Boite) {
    match acc {
        None => *acc = Some(b),
        Some(a) => a.englobe(&b),
    }
}
