use super::super::objets::*;
use super::super::selection::Cible;
use super::super::types::Formalisme;
use super::Document;

fn boite_de_rects(g: HeritageRectsLoo) -> Boite {
    let xs = [g.rect[0], g.rect[2], g.rect2[0], g.rect2[2]];
    let ys = [g.rect[1], g.rect[3], g.rect2[1], g.rect2[3]];
    let x0 = xs.into_iter().min().unwrap() as i64;
    let x1 = xs.into_iter().max().unwrap() as i64;
    let y0 = ys.into_iter().min().unwrap() as i64;
    let y1 = ys.into_iter().max().unwrap() as i64;
    Boite {
        x: x0 as f32,
        y: y0 as f32,
        l: (x1 - x0) as f32,
        h: (y1 - y0) as f32,
    }
}

impl Document {
    /// Les chaînes préservées ne peuvent accompagner un déplacement que si
    /// aucune coordonnée absolue n'y est stockée.
    pub(crate) fn geometrie_heritage_relative(&self, h: &Heritage) -> bool {
        let semantique = h.liens_enfants.iter()
            .filter_map(|p| p.chain_loo.as_ref())
            .all(chaine_geometrie_relative);
        let autonomes = self.chaines_arc_uml_loo.iter()
            .filter(|chain| chain.records.iter().any(|rec| {
                rec.proprietaire == ArcProprietaireLoo::Heritage(h.id)
            }))
            .all(chaine_geometrie_relative);
        semantique && autonomes
    }

    /// Géométrie fraîche partagée par le rendu, le ciblage, les bornes, le
    /// déplacement et le writer. Les participants et les chaînes absolues
    /// invalident aussi le rejeu après une édition directe du JSON. Les méthodes
    /// d'édition invalident explicitement les instantanés pour édition-restauration.
    pub(crate) fn rectangles_heritage_frais(&self, h: &Heritage) -> Option<HeritageRectsLoo> {
        if h.geometrie_loo_invalidee {
            return None;
        }
        let brut = h.rect_loo.as_ref()?;
        let geometrie = brut.rectangles_frais(h)?;
        if brut.participants.len() != 1 + h.enfants.len()
            || !std::iter::once(h.parent_id)
                .chain(h.enfants.iter().copied())
                .zip(&brut.participants)
                .all(|(id, p)| self.entite(id).is_some_and(|e| p.frais(e)))
            || translation_heritage_invalide(h, self.geometrie_heritage_relative(h))
        {
            return None;
        }
        Some(geometrie)
    }

    fn boite_heritage(&self, h: &Heritage, formalisme: Formalisme) -> Option<Boite> {
        if formalisme == Formalisme::Uml {
            return None;
        }
        self.rectangles_heritage_frais(h).map(boite_de_rects)
    }

    pub(crate) fn invalider_geometrie_participant(&mut self, entite_id: u32) {
        let heritages: Vec<u32> = self.heritages.iter()
            .filter(|h| h.parent_id == entite_id || h.enfants.contains(&entite_id))
            .map(|h| h.id)
            .collect();
        for h in &mut self.heritages {
            if heritages.contains(&h.id) {
                h.invalider_rect_loo();
            }
        }
        for chain in &mut self.chaines_arc_uml_loo {
            let concernee = chain.records.iter().any(|rec| match rec.proprietaire {
                ArcProprietaireLoo::Entite(id) => id == entite_id,
                ArcProprietaireLoo::Heritage(id) => heritages.contains(&id),
                _ => false,
            });
            if concernee {
                chain.geometrie_invalidee = true;
            }
        }
    }

    /// Boîte englobante de tout le contenu (pour « Ajuster la vue »).
    /// None si le document est vide.
    pub fn bornes(&self, voir_types: bool, voir_rubriques: bool, formalisme: Formalisme) -> Option<Boite> {
        let mut acc: Option<Boite> = None;
        for e in &self.entites {
            englobe_opt(&mut acc, e.boite(voir_types, voir_rubriques));
        }
        for a in &self.associations {
            englobe_opt(&mut acc, a.boite());
        }
        for h in &self.heritages {
            if let Some(b) = self.boite_heritage(h, formalisme) {
                englobe_opt(&mut acc, b);
            }
        }
        for i in &self.illustrations {
            englobe_opt(&mut acc, i.boite());
        }
        acc
    }


    /// Boîte englobante d'un objet (alignement, sélection rectangulaire).
    /// None pour les liens et pour un héritage sans géométrie brute fraîche.
    pub fn boite_cible(&self, c: Cible, voir_types: bool, voir_rubriques: bool, formalisme: Formalisme) -> Option<Boite> {
        match c {
            Cible::Entite(id) => self.entite(id).map(|e| e.boite(voir_types, voir_rubriques)),
            Cible::Association(id) => self.association(id).map(|a| a.boite()),
            Cible::Heritage(id) => self.heritages.iter()
                .find(|h| h.id == id)
                .and_then(|h| self.boite_heritage(h, formalisme)),
            Cible::Illustration(id) => self
                .illustrations
                .iter()
                .find(|i| i.id() == id)
                .map(|i| i.boite()),
            _ => None,
        }
    }

    /// Largeur minimale d'affichage d'une entité (plancher de contenu) ;
    /// None pour les autres objets (les associations sont auto-dimensionnées
    /// dans l'original : leur géométrie n'est pas persistée manuellement).
    pub fn largeur_min_cible(&self, c: Cible, voir_types: bool) -> Option<f32> {
        match c {
            Cible::Entite(id) => self.entite(id).map(|e| e.largeur_min(voir_types)),
            _ => None,
        }
    }

    /// Redimensionne une entité : nouvelle position du bord gauche `x` et
    /// nouvelle `largeur` (le geste de la poignée gauche garde le bord droit
    /// fixe en déplaçant x). Renvoie true si la géométrie a changé.
    /// Seules les entités sont redimensionnables (largeur persistée dans le
    /// rect du CDrawEntite ; hauteur auto selon les rubriques).
    pub fn redimensionner_cible(&mut self, c: Cible, x: f32, largeur: f32) -> bool {
        match c {
            Cible::Entite(id) => {
                let modifie = match self.entite_mut(id) {
                    Some(e) if e.x != x || e.largeur != largeur => {
                        e.x = x;
                        e.largeur = largeur;
                        true
                    }
                    _ => false,
                };
                if modifie {
                    self.invalider_geometrie_participant(id);
                }
                modifie
            }
            _ => false,
        }
    }

    /// Déplace un objet de `(dx, dy)`. Un héritage brut n'est déplacé qu'en
    /// MCD/MLD, si ses deux RECT restent une translation pure et si ses chaînes
    /// brutes n'ont aucune coordonnée absolue. Faux pour les liens et les autres cas.
    pub fn deplacer_cible(&mut self, c: Cible, dx: f32, dy: f32, formalisme: Formalisme) -> bool {
        match c {
            Cible::Entite(id) => {
                let modifie = match self.entite_mut(id) {
                    Some(e) => {
                        e.x += dx;
                        e.y += dy;
                        true
                    }
                    None => false,
                };
                if modifie && (dx != 0.0 || dy != 0.0) {
                    self.invalider_geometrie_participant(id);
                }
                modifie
            }
            Cible::Association(id) => match self.association_mut(id) {
                Some(a) => {
                    a.x += dx;
                    a.y += dy;
                    true
                }
                None => false,
            },
            Cible::Heritage(id) => {
                if formalisme == Formalisme::Uml || (dx == 0.0 && dy == 0.0) {
                    return false;
                }
                let Some(index) = self.heritages.iter().position(|h| h.id == id) else {
                    return false;
                };
                if !self.geometrie_heritage_relative(&self.heritages[index])
                    || self.rectangles_heritage_frais(&self.heritages[index]).is_none()
                {
                    return false;
                }
                self.heritages[index].rect_loo.as_mut().unwrap().deplacer(dx, dy)
            }
            Cible::Illustration(id) => {
                let Some(i) = self.illustrations.iter_mut().find(|i| i.id() == id) else {
                    return false;
                };
                match i {
                    Illustration::Texte { x, y, .. } => {
                        *x += dx;
                        *y += dy;
                    }
                    Illustration::Rectangle { x1, y1, x2, y2, .. }
                    | Illustration::Ellipse { x1, y1, x2, y2, .. }
                    | Illustration::Image { x1, y1, x2, y2, .. }
                    | Illustration::Prof { x1, y1, x2, y2, .. }
                    | Illustration::Regle { x1, y1, x2, y2, .. }
                    | Illustration::Titre { x1, y1, x2, y2, .. } => {
                        *x1 += dx;
                        *y1 += dy;
                        *x2 += dx;
                        *y2 += dy;
                    }
                    Illustration::Contrainte { x, y, .. }
                    | Illustration::Cif { x, y, .. } => {
                        *x += dx;
                        *y += dy;
                    }
                    Illustration::Ligne { points, .. }
                    | Illustration::Fleche { points, .. }
                    | Illustration::Crayon { points, .. } => {
                        for p in points.iter_mut() {
                            p[0] += dx;
                            p[1] += dy;
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }
}
