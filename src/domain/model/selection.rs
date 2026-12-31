//! Sélection et outils : Cible, Selection, PressePapiers, Outil, Alignement,
//! OrdreZ. Responsabilité : état de sélection et commandes de presse-papiers.
//! Extrait de model.rs le 2026-12-27 (refactoring SOLID).

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use super::document::Document;

/// Référence à un seul objet du document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cible {
    Entite(u32),
    Association(u32),
    Lien(u32),
    Heritage(u32),
    Illustration(u32),
}

/// Sélection courante : un ensemble d'objets (multi-sélection).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selection {
    pub entites: BTreeSet<u32>,
    pub associations: BTreeSet<u32>,
    pub liens: BTreeSet<u32>,
    pub heritages: BTreeSet<u32>,
    pub illustrations: BTreeSet<u32>,
}

impl Selection {
    pub fn vide(&self) -> bool {
        self.entites.is_empty()
            && self.associations.is_empty()
            && self.liens.is_empty()
            && self.heritages.is_empty()
            && self.illustrations.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entites.len()
            + self.associations.len()
            + self.liens.len()
            + self.heritages.len()
            + self.illustrations.len()
    }

    pub fn effacer(&mut self) {
        *self = Self::default();
    }

    pub fn contient(&self, c: Cible) -> bool {
        match c {
            Cible::Entite(id) => self.entites.contains(&id),
            Cible::Association(id) => self.associations.contains(&id),
            Cible::Lien(id) => self.liens.contains(&id),
            Cible::Heritage(id) => self.heritages.contains(&id),
            Cible::Illustration(id) => self.illustrations.contains(&id),
        }
    }

    pub fn ajouter(&mut self, c: Cible) {
        match c {
            Cible::Entite(id) => { self.entites.insert(id); }
            Cible::Association(id) => { self.associations.insert(id); }
            Cible::Lien(id) => { self.liens.insert(id); }
            Cible::Heritage(id) => { self.heritages.insert(id); }
            Cible::Illustration(id) => { self.illustrations.insert(id); }
        }
    }

    /// Ajoute l'objet, ou le retire s'il y est déjà (Maj+clic).
    pub fn basculer(&mut self, c: Cible) {
        let present = self.contient(c);
        if present {
            self.retirer(c);
        } else {
            self.ajouter(c);
        }
    }

    pub fn retirer(&mut self, c: Cible) {
        match c {
            Cible::Entite(id) => { self.entites.remove(&id); }
            Cible::Association(id) => { self.associations.remove(&id); }
            Cible::Lien(id) => { self.liens.remove(&id); }
            Cible::Heritage(id) => { self.heritages.remove(&id); }
            Cible::Illustration(id) => { self.illustrations.remove(&id); }
        }
    }

    /// Remplace toute la sélection par cet objet.
    pub fn definir(&mut self, c: Cible) {
        self.effacer();
        self.ajouter(c);
    }

    /// L'unique objet sélectionné, si la sélection n'en contient qu'un.
    pub fn unaire(&self) -> Option<Cible> {
        let mut cibles = self.cibles();
        if cibles.len() == 1 { cibles.pop() } else { None }
    }

    /// Tous les objets sélectionnés, dans un ordre stable.
    pub fn cibles(&self) -> Vec<Cible> {
        let mut v = Vec::with_capacity(self.len());
        v.extend(self.entites.iter().map(|&id| Cible::Entite(id)));
        v.extend(self.associations.iter().map(|&id| Cible::Association(id)));
        v.extend(self.liens.iter().map(|&id| Cible::Lien(id)));
        v.extend(self.heritages.iter().map(|&id| Cible::Heritage(id)));
        v.extend(self.illustrations.iter().map(|&id| Cible::Illustration(id)));
        v
    }

    /// Sélectionne tous les objets du document.
    pub fn tout_selectionner(&mut self, doc: &Document) {
        self.effacer();
        self.entites = doc.entites.iter().map(|e| e.id).collect();
        self.associations = doc.associations.iter().map(|a| a.id).collect();
        self.liens = doc.liens.iter().map(|l| l.id).collect();
        self.heritages = doc.heritages.iter().map(|h| h.id).collect();
        self.illustrations = doc.illustrations.iter().map(|i| i.id()).collect();
    }

    /// Inverse la sélection : les objets non sélectionnés le deviennent et
    /// inversement (commande « Inverser » de l'original).
    pub fn inverser(&mut self, doc: &Document) {
        fn complement(courant: &BTreeSet<u32>, tous: impl Iterator<Item = u32>) -> BTreeSet<u32> {
            tous.filter(|id| !courant.contains(id)).collect()
        }
        self.entites = complement(&self.entites, doc.entites.iter().map(|e| e.id));
        self.associations = complement(&self.associations, doc.associations.iter().map(|a| a.id));
        self.liens = complement(&self.liens, doc.liens.iter().map(|l| l.id));
        self.heritages = complement(&self.heritages, doc.heritages.iter().map(|h| h.id));
        self.illustrations = complement(&self.illustrations, doc.illustrations.iter().map(|i| i.id()));
    }
}

/// Commande d'alignement des objets sélectionnés.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignement {
    Gauche,
    Droite,
    Haut,
    Bas,
    CentreX,
    CentreY,
}

/// Ordre z (plan) d'un objet dans sa catégorie de dessin — commandes
/// ID_PREMIER / ID_DERNIER / ID_DEVANT / ID_DERRIERE du ruban de l'original.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrdreZ {
    /// Au premier plan (fin du vecteur = dessiné en dernier, donc au-dessus)
    Premier,
    /// Au dernier plan (début du vecteur = dessiné en premier, donc dessous)
    Dernier,
    /// Un cran vers l'avant
    Devant,
    /// Un cran vers l'arrière
    Derriere,
}

/// Format d'échange du presse-papiers (copier/coller d'extraits de document).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PressePapiers {
    pub format: String,
    pub document: Document,
}

impl PressePapiers {
    pub const FORMAT: &'static str = "tuxloop-presse-papiers";
    /// Ancien identifiant accepté à la lecture pour ne pas casser les copies existantes.
    const ANCIEN_FORMAT: &'static str = "looping-presse-papiers";

    pub fn nouveau(document: Document) -> Self {
        Self { format: Self::FORMAT.into(), document }
    }

    /// Décode un extrait Tuxloop ou un extrait dans l'ancien format Looping.
    pub fn depuis_texte(texte: &str) -> Option<Self> {
        let pp: PressePapiers = serde_json::from_str(texte).ok()?;
        if pp.format == Self::FORMAT || pp.format == Self::ANCIEN_FORMAT {
            Some(pp)
        } else {
            None
        }
    }
}

/// Les outils de la barre MCD/Illustration (l'outil actif de l'éditeur)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outil {
    Selection,
    Entite,
    Association,
    Heritage,
    Lien,
    Cassure,
    Texte,
    Ligne,
    Fleche,
    Rectangle,
    Ellipse,
    Crayon,
    Image,
    Prof,
    Contrainte,
    Regle,
}

impl Outil {
    /// Le message de la barre d'état pour chaque outil (indications claires)
    pub fn indication(&self) -> &'static str {
        match self {
            Self::Selection => "Sélection : cliquez un objet pour le sélectionner, glissez pour le déplacer.",
            Self::Entite => "Entité : cliquez dans la feuille pour créer une entité.",
            Self::Association => "Association : cliquez dans la feuille pour créer une association.",
            Self::Heritage => "Héritage : cliquez d'abord l'entité PARENTE, puis chaque entité ENFANT. Clic droit ou Échap pour terminer.",
            Self::Lien => "Lien : cliquez une entité puis une association pour les relier.",
            Self::Cassure => "Cassure : cliquez sur un lien pour ajouter un point de pliure. Glissez un point existant pour le déplacer. Clic droit sur un point pour le supprimer.",
            Self::Texte => "Texte : glissez un rectangle pour placer une zone de texte (titre).",
            Self::Ligne => "Ligne : glissez d'un point à l'autre, ou cliquez sommet par sommet (double-clic pour terminer).",
            Self::Fleche => "Flèche : glissez du départ vers la pointe, ou cliquez sommet par sommet (double-clic pour terminer).",
            Self::Rectangle => "Rectangle : glissez d'un coin à l'autre.",
            Self::Ellipse => "Ellipse : glissez d'un coin à l'autre.",
            Self::Crayon => "Crayon : dessinez à main levée.",
            Self::Image => "Image : glissez un rectangle pour placer l'image (chargée depuis le chemin stocké).",
            Self::Prof => "Prof : glissez un rectangle pour placer le professeur. La flèche pointillée vise un point à gauche du rectangle.",
            Self::Contrainte => "Contrainte : cliquez pour placer la contrainte, puis cliquez entités/associations pour les lier. Clic droit pour terminer.",
            Self::Regle => "Règle : glissez un rectangle pour placer la règle de gestion.",
        }
    }
}
