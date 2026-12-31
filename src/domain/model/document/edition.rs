//! Édition du document : suppression, alignement et ordre Z.
use super::super::objets::{Boite, OperationRubrique, Rubrique};
use super::super::selection::{Alignement, Cible, OrdreZ, Selection};
use super::super::types::Formalisme;
use super::{Document, proprietaires_chaine_presents};

fn noms_identiques(rubriques: &[Rubrique], noms_avant: &[String]) -> bool {
    rubriques.len() == noms_avant.len()
        && rubriques.iter().zip(noms_avant).all(|(r, nom)| r.nom == *nom)
}

fn applique_operations_rubriques(
    rubriques: &mut Vec<Rubrique>,
    operations: &[OperationRubrique],
    ajout: Option<&Rubrique>,
    suivant_id: &mut u32,
) -> bool {
    let mut changee = false;
    for operation in operations {
        match *operation {
            OperationRubrique::Suppression(index) => {
                if index < rubriques.len() {
                    rubriques.remove(index);
                    changee = true;
                }
            }
            OperationRubrique::Ajout => {
                if let Some(source) = ajout {
                    let mut copie = source.clone();
                    copie.id = *suivant_id;
                    *suivant_id += 1;
                    copie.element_loo = None;
                    copie.sql_loo = None;
                    rubriques.push(copie);
                    changee = true;
                }
            }
        }
    }
    changee
}

impl Document {
    fn propager_operations_vers_boites_uml(
        &mut self,
        parent: u32,
        exclure: Option<u32>,
        operations: &[OperationRubrique],
        noms_avant: &[String],
        ajout: Option<&Rubrique>,
    ) {
        let mut invalidees = Vec::new();
        let suivant_id = &mut self.suivant_id;
        for e in self.entites.iter_mut().filter(|e| {
            Some(e.id) != exclure
                && e.uml_loo.as_ref().and_then(|u| u.parent) == Some(parent)
        }) {
            if !noms_identiques(&e.rubriques, noms_avant) {
                continue;
            }
            if applique_operations_rubriques(&mut e.rubriques, operations, ajout, suivant_id) {
                e.invalider_hauteur_stockee();
                invalidees.push(e.id);
            }
        }
        for id in invalidees {
            self.invalider_geometrie_participant(id);
        }
    }

    /// Répercute un ajout/suppression entre une relation et ses boîtes UML.
    /// Une cible dont les noms ne correspondent plus à ceux de la source avant
    /// l'édition n'est pas modifiée positionnellement.
    pub fn propager_operations_rubriques_uml(
        &mut self,
        source: Cible,
        operations: &[OperationRubrique],
        noms_avant: &[String],
    ) {
        if operations.is_empty() {
            return;
        }
        match source {
            Cible::Association(parent) => {
                let ajout = if operations.contains(&OperationRubrique::Ajout) {
                    self.association(parent).and_then(|a| a.rubriques.last()).cloned()
                } else {
                    None
                };
                self.propager_operations_vers_boites_uml(
                    parent, None, operations, noms_avant, ajout.as_ref());
            }
            Cible::Entite(id) => {
                let Some(parent) = self.entite(id)
                    .and_then(|e| e.uml_loo.as_ref())
                    .and_then(|u| u.parent) else {
                    return;
                };
                let ajout = if operations.contains(&OperationRubrique::Ajout) {
                    self.entite(id).and_then(|e| e.rubriques.last()).cloned()
                } else {
                    None
                };
                let suivant_id = &mut self.suivant_id;
                if let Some(a) = self.associations.iter_mut().find(|a| a.id == parent) {
                    if noms_identiques(&a.rubriques, noms_avant) {
                        let _ = applique_operations_rubriques(
                            &mut a.rubriques, operations, ajout.as_ref(), suivant_id);
                    }
                }
                self.propager_operations_vers_boites_uml(
                    parent, Some(id), operations, noms_avant, ajout.as_ref());
            }
            _ => {}
        }
    }

    /// Suppression avec nettoyage des dépendances (liens, héritages).
    /// Une boîte UML ne peut pas être supprimée seule : sa relation parente
    /// doit l'être aussi. La suppression de la relation emporte ses boîtes.
    pub fn supprimer(&mut self, sel: &Selection) {
        let mut entites = sel.entites.clone();
        entites.retain(|id| {
            self.entites.iter().find(|e| e.id == *id)
                .and_then(|e| e.uml_loo.as_ref())
                .and_then(|u| u.parent)
                .map(|parent| sel.associations.contains(&parent))
                .unwrap_or(true)
        });
        for &parent in &sel.associations {
            for e in self.entites.iter().filter(|e| {
                e.uml_loo.as_ref().and_then(|u| u.parent) == Some(parent)
            }) {
                entites.insert(e.id);
            }
        }
        for &id in &entites {
            self.liens.retain(|l| l.entite_id != id);
            for h in &mut self.heritages {
                let avant = h.enfants.len();
                h.enfants.retain(|c| *c != id);
                if h.enfants.len() != avant {
                    h.invalider_semantique_loo();
                }
            }
            self.entites.retain(|e| e.id != id);
        }
        if !entites.is_empty() {
            // héritages sans parent supprimé ou sans enfant restant
            self.heritages.retain(|h| !entites.contains(&h.parent_id) && !h.enfants.is_empty());
        }
        for &id in &sel.associations {
            self.liens.retain(|l| l.association_id != id);
            self.associations.retain(|a| a.id != id);
        }
        self.liens.retain(|l| !sel.liens.contains(&l.id));
        self.heritages.retain(|h| !sel.heritages.contains(&h.id));
        self.illustrations.retain(|i| !sel.illustrations.contains(&i.id()));
        let chaines = std::mem::take(&mut self.chaines_arc_uml_loo);
        self.chaines_arc_uml_loo = chaines.into_iter()
            .filter(|chain| proprietaires_chaine_presents(self, chain))
            .collect();
    }
    /// Aligne les objets sélectionnés (entités, associations, illustrations) sur le
    /// bord ou le centre de référence du groupe. Faux si moins de 2 objets positionnés.
    pub fn aligner(&mut self, sel: &Selection, mode: Alignement, voir_types: bool, voir_rubriques: bool, formalisme: Formalisme) -> bool {
        let cibles: Vec<(Cible, Boite)> = sel
            .cibles()
            .iter()
            .filter_map(|&c| self.boite_cible(c, voir_types, voir_rubriques, formalisme).map(|b| (c, b)))
            .collect();
        if cibles.len() < 2 {
            return false;
        }
        let reference = match mode {
            Alignement::Gauche => cibles.iter().map(|(_, b)| b.x).fold(f32::INFINITY, f32::min),
            Alignement::Droite => {
                cibles.iter().map(|(_, b)| b.x + b.l).fold(f32::NEG_INFINITY, f32::max)
            }
            Alignement::Haut => cibles.iter().map(|(_, b)| b.y).fold(f32::INFINITY, f32::min),
            Alignement::Bas => {
                cibles.iter().map(|(_, b)| b.y + b.h).fold(f32::NEG_INFINITY, f32::max)
            }
            Alignement::CentreX => {
                cibles.iter().map(|(_, b)| b.x + b.l / 2.0).sum::<f32>() / cibles.len() as f32
            }
            Alignement::CentreY => {
                cibles.iter().map(|(_, b)| b.y + b.h / 2.0).sum::<f32>() / cibles.len() as f32
            }
        };
        let mut bouge = false;
        for (c, b) in &cibles {
            let (dx, dy) = match mode {
                Alignement::Gauche => (reference - b.x, 0.0),
                Alignement::Droite => (reference - (b.x + b.l), 0.0),
                Alignement::Haut => (0.0, reference - b.y),
                Alignement::Bas => (0.0, reference - (b.y + b.h)),
                Alignement::CentreX => (reference - (b.x + b.l / 2.0), 0.0),
                Alignement::CentreY => (0.0, reference - (b.y + b.h / 2.0)),
            };
            if dx != 0.0 || dy != 0.0 {
                bouge |= self.deplacer_cible(*c, dx, dy, formalisme);
            }
        }
        bouge
    }

    /// Change l'ordre z (plan) des objets sélectionnés dans leur catégorie :
    /// dans chaque vecteur, un objet plus loin est dessiné plus tard donc
    /// au-dessus (commandes ID_PREMIER/ID_DERNIER/ID_DEVANT/ID_DERRIERE du
    /// ruban de l'original). Renvoie vrai si l'ordre a changé.
    pub fn ordre_z(&mut self, sel: &Selection, mode: OrdreZ) -> bool {
        fn applique<T>(v: &mut Vec<T>, ids: &std::collections::BTreeSet<u32>, id_de: impl Fn(&T) -> u32, mode: OrdreZ) -> bool {
            let avant: Vec<u32> = v.iter().map(|x| id_de(x)).collect();
            match mode {
                OrdreZ::Premier | OrdreZ::Dernier => {
                    // reconstruit le vecteur : sélectionnés groupés à la fin (Premier,
                    // dessiné au-dessus) ou au début (Dernier), ordre relatif préservé
                    let mut rest: Vec<T> = Vec::with_capacity(v.len());
                    let mut pris: Vec<T> = Vec::new();
                    for x in v.drain(..) {
                        if ids.contains(&id_de(&x)) { pris.push(x); } else { rest.push(x); }
                    }
                    match mode {
                        OrdreZ::Premier => rest.extend(pris),
                        _ => { pris.extend(rest); rest = pris; }
                    }
                    *v = rest;
                }
                OrdreZ::Devant => {
                    // échange chaque sélectionné avec son successeur (de la fin vers le début)
                    for i in (0..v.len().saturating_sub(1)).rev() {
                        if ids.contains(&id_de(&v[i])) && !ids.contains(&id_de(&v[i + 1])) {
                            v.swap(i, i + 1);
                        }
                    }
                }
                OrdreZ::Derriere => {
                    for i in 1..v.len() {
                        if ids.contains(&id_de(&v[i])) && !ids.contains(&id_de(&v[i - 1])) {
                            v.swap(i, i - 1);
                        }
                    }
                }
            }
            let apres: Vec<u32> = v.iter().map(|x| id_de(x)).collect();
            avant != apres
        }
        let mut change = false;
        change |= applique(&mut self.illustrations, &sel.illustrations, |i| i.id(), mode);
        change |= applique(&mut self.entites, &sel.entites, |e| e.id, mode);
        change |= applique(&mut self.associations, &sel.associations, |a| a.id, mode);
        change
    }
}

