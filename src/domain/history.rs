//! domain/history.rs — Historique « annuler / refaire » (pur, aucune dépendance UI).
//! Une seule responsabilité : mémoriser les états passés du document.
//! Les états sont des clones du Document (sérialisable, donc reproductible à l'identique).

use crate::domain::model::Document;

/// Pile d'annulation + pile de rétablissement, plafonnée pour ne pas grossir indéfiniment.
pub struct Historique {
    annuler: Vec<Document>,
    refaire: Vec<Document>,
    limite: usize,
}

impl Historique {
    pub fn nouveau() -> Self {
        Self { annuler: Vec::new(), refaire: Vec::new(), limite: 200 }
    }

    /// Enregistre l'état AVANT une modification.
    /// Toute nouvelle modification invalide la pile « refaire ».
    pub fn pousser(&mut self, avant: &Document) {
        self.annuler.push(avant.clone());
        if self.annuler.len() > self.limite {
            self.annuler.remove(0);
        }
        self.refaire.clear();
    }

    pub fn peut_annuler(&self) -> bool {
        !self.annuler.is_empty()
    }

    pub fn peut_refaire(&self) -> bool {
        !self.refaire.is_empty()
    }

    /// Revient à l'état précédent ; renvoie le document restauré.
    pub fn annuler(&mut self, courant: &Document) -> Option<Document> {
        let avant = self.annuler.pop()?;
        self.refaire.push(courant.clone());
        Some(avant)
    }

    /// Rétablit l'état annulé ; renvoie le document restauré.
    pub fn refaire(&mut self, courant: &Document) -> Option<Document> {
        let apres = self.refaire.pop()?;
        self.annuler.push(courant.clone());
        Some(apres)
    }

    pub fn vider(&mut self) {
        self.annuler.clear();
        self.refaire.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc_avec(n: u32) -> Document {
        let mut d = Document::neuf();
        d.suivant_id = n;
        d
    }

    #[test]
    fn annuler_refaire_en_sequence() {
        let mut h = Historique::nouveau();
        let d0 = doc_avec(1);
        let d1 = doc_avec(2);
        let d2 = doc_avec(3);

        h.pousser(&d0); // l'utilisateur passe de d0 à d1
        h.pousser(&d1); // puis de d1 à d2
        assert!(h.peut_annuler());

        // annuler deux fois : d2 -> d1 -> d0
        let courant = h.annuler(&d2).unwrap();
        assert_eq!(courant, d1);
        let courant = h.annuler(&courant).unwrap();
        assert_eq!(courant, d0);
        assert!(!h.peut_annuler());
        assert!(h.peut_refaire());

        // refaire deux fois : d0 -> d1 -> d2
        let courant = h.refaire(&courant).unwrap();
        assert_eq!(courant, d1);
        let courant = h.refaire(&courant).unwrap();
        assert_eq!(courant, d2);
        assert!(h.peut_annuler());
        assert!(!h.peut_refaire());
    }

    #[test]
    fn modification_invalide_refaire() {
        let mut h = Historique::nouveau();
        let d0 = doc_avec(1);
        let d1 = doc_avec(2);
        h.pousser(&d0);
        let _ = h.annuler(&d1);
        assert!(h.peut_refaire());
        h.pousser(&d0); // nouvelle branche
        assert!(!h.peut_refaire());
    }
}
