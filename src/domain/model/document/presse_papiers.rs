//! Extraction et collage de sous-documents avec remappage des identifiants.
use std::collections::BTreeMap;
use super::super::objets::*;
use super::super::selection::Selection;
use super::{Document, proprietaires_chaine_presents};

impl Document {
    /// Extrait le sous-document correspondant à la sélection (presse-papiers) :
    /// objets sélectionnés, plus les extrémités des liens/héritages explicitement
    /// sélectionnés ; liens dont les deux extrémités sont présentes ; héritages
    /// dont le parent est présent, enfants ramenés à ceux présents.
    pub fn extraire(&self, sel: &Selection) -> Document {
        let mut ids_entites = sel.entites.clone();
        let mut ids_assocs = sel.associations.clone();
        for &lid in &sel.liens {
            if let Some(l) = self.liens.iter().find(|l| l.id == lid) {
                ids_entites.insert(l.entite_id);
                ids_assocs.insert(l.association_id);
            }
        }
        for &hid in &sel.heritages {
            if let Some(h) = self.heritages.iter().find(|h| h.id == hid) {
                ids_entites.insert(h.parent_id);
                ids_entites.extend(h.enfants.iter().copied());
            }
        }
        // Fermeture symétrique des dépendances UML : une boîte emporte sa
        // relation, et une relation emporte toutes les boîtes qu'elle possède.
        loop {
            let avant = (ids_entites.len(), ids_assocs.len());
            for e in self.entites.iter().filter(|e| ids_entites.contains(&e.id)) {
                if let Some(parent) = e.uml_loo.as_ref().and_then(|u| u.parent) {
                    ids_assocs.insert(parent);
                }
            }
            for e in self.entites.iter().filter(|e| {
                e.uml_loo.as_ref().and_then(|u| u.parent)
                    .map(|parent| ids_assocs.contains(&parent))
                    .unwrap_or(false)
            }) {
                ids_entites.insert(e.id);
            }
            if avant == (ids_entites.len(), ids_assocs.len()) {
                break;
            }
        }
        let mut doc = Document::neuf();
        doc.entites = self
            .entites
            .iter()
            .filter(|e| ids_entites.contains(&e.id))
            .cloned()
            .collect();
        doc.associations = self
            .associations
            .iter()
            .filter(|a| ids_assocs.contains(&a.id))
            .cloned()
            .collect();
        doc.illustrations = self
            .illustrations
            .iter()
            .filter(|i| sel.illustrations.contains(&i.id()))
            .cloned()
            .collect();
        doc.liens = self
            .liens
            .iter()
            .filter(|l| {
                sel.liens.contains(&l.id)
                    || (ids_entites.contains(&l.entite_id) && ids_assocs.contains(&l.association_id))
            })
            .cloned()
            .collect();
        doc.heritages = self
            .heritages
            .iter()
            .filter(|h| sel.heritages.contains(&h.id) || ids_entites.contains(&h.parent_id))
            .map(|h| {
                let mut h = h.clone();
                let avant = h.enfants.len();
                h.enfants.retain(|&c| ids_entites.contains(&c));
                if h.enfants.len() != avant {
                    h.invalider_semantique_loo();
                }
                h
            })
            .filter(|h| !h.enfants.is_empty())
            .collect();
        doc.chaines_arc_uml_loo = self.chaines_arc_uml_loo.iter()
            .filter(|chain| proprietaires_chaine_presents(&doc, chain))
            .cloned()
            .collect();
        doc
    }

    /// Colle un extrait : nouveaux identifiants, positions décalées de (dx, dy).
    /// Les liens/héritages dont les extrémités manquent sont ignorés.
    /// Renvoie la sélection des objets collés.
    pub fn coller(&mut self, extrait: &Document, dx: f32, dy: f32) -> Result<Selection, String> {
        let deplacement = dx != 0.0 || dy != 0.0;
        for e in &extrait.entites {
            if let Some(parent) = e.uml_loo.as_ref().and_then(|u| u.parent) {
                if !extrait.associations.iter().any(|a| a.id == parent) {
                    return Err(format!(
                        "boîte UML « {} » : relation parente {parent} absente de l'extrait",
                        e.nom
                    ));
                }
            }
        }
        let mut sel = Selection::default();
        let mut ids: BTreeMap<u32, u32> = BTreeMap::new();
        let mut ids_heritages: BTreeMap<u32, u32> = BTreeMap::new();
        for e in &extrait.entites {
            let nid = self.next_id();
            ids.insert(e.id, nid);
            let mut e = e.clone();
            e.id = nid;
            e.x += dx;
            e.y += dy;
            for r in &mut e.rubriques {
                r.id = self.next_id();
            }
            self.entites.push(e);
            sel.entites.insert(nid);
        }
        for a in &extrait.associations {
            let nid = self.next_id();
            ids.insert(a.id, nid);
            let mut a = a.clone();
            a.id = nid;
            a.x += dx;
            a.y += dy;
            for r in &mut a.rubriques {
                r.id = self.next_id();
            }
            self.associations.push(a);
            sel.associations.insert(nid);
        }
        // Remappe uniquement les boîtes collées ; les entités déjà présentes
        // dans le document cible ne doivent pas être modifiées.
        for &nid in &sel.entites {
            if let Some(e) = self.entite_mut(nid) {
                if let Some(uml) = e.uml_loo.as_mut() {
                    uml.parent = uml.parent.and_then(|parent| ids.get(&parent).copied());
                }
            }
        }
        for i in &extrait.illustrations {
            let nid = self.next_id();
            ids.insert(i.id(), nid);
            let mut i = i.clone();
            match &mut i {
                Illustration::Texte { id, x, y, .. } => {
                    *id = nid;
                    *x += dx;
                    *y += dy;
                }
                Illustration::Rectangle { id, x1, y1, x2, y2, .. }
                | Illustration::Ellipse { id, x1, y1, x2, y2, .. }
                | Illustration::Image { id, x1, y1, x2, y2, .. }
                | Illustration::Regle { id, x1, y1, x2, y2, .. } => {
                    *id = nid;
                    *x1 += dx;
                    *y1 += dy;
                    *x2 += dx;
                    *y2 += dy;
                }
                Illustration::Titre { id, x1, y1, x2, y2, titre_loo, .. } => {
                    *id = nid;
                    *x1 += dx;
                    *y1 += dy;
                    *x2 += dx;
                    *y2 += dy;
                    // Un titre collé est nouveau : ne pas rejouer sa forme absolue.
                    *titre_loo = None;
                }
                Illustration::Contrainte { id, x, y, arcs_loo, rect_loo, .. } => {
                    *id = nid;
                    *x += dx;
                    *y += dy;
                    // Une contrainte collée est nouvelle : ne jamais rejouer
                    // les arcs, propriétaires ou coordonnées absolues de l'original.
                    *arcs_loo = None;
                    *rect_loo = None;
                }
                Illustration::Cif { id, x, y, .. } => {
                    *id = nid;
                    *x += dx;
                    *y += dy;
                }
                Illustration::Prof { id, x1, y1, x2, y2, px, py, .. } => {
                    *id = nid;
                    *x1 += dx;
                    *y1 += dy;
                    *x2 += dx;
                    *y2 += dy;
                    *px += dx;
                    *py += dy;
                }
                Illustration::Ligne { id, points, .. }
                | Illustration::Fleche { id, points, .. }
                | Illustration::Crayon { id, points, .. } => {
                    *id = nid;
                    for p in points.iter_mut() {
                        p[0] += dx;
                        p[1] += dy;
                    }
                }
            }
            self.illustrations.push(i);
            sel.illustrations.insert(nid);
        }
        for l in &extrait.liens {
            let (Some(&e), Some(&a)) = (ids.get(&l.entite_id), ids.get(&l.association_id)) else {
                continue;
            };
            let nid = self.next_id();
            self.liens.push(Lien {
                id: nid,
                entite_id: e,
                association_id: a,
                card_entite: l.card_entite,
                card_asso: l.card_asso,
                points: l.points.clone(),
                role_libelle: l.role_libelle.clone(),
                role_afficher: l.role_afficher,
                identifiant_relatif: l.identifiant_relatif,
                card_min: l.card_min,
                card_max: l.card_max,
                suffixer_cles: l.suffixer_cles,
                renommer_cle: l.renommer_cle,
                lissage: l.lissage,
                // Un lien collé est nouveau : ni ancien propriétaire ni ancienne étiquette.
                layout_loo: None,
                chain_loo: None,
            });
            sel.liens.insert(nid);
        }
        for h in &extrait.heritages {
            let Some(&parent) = ids.get(&h.parent_id) else { continue };
            let enfants: Vec<u32> = h.enfants.iter().filter_map(|c| ids.get(c).copied()).collect();
            if enfants.is_empty() {
                continue;
            }
            let nid = self.next_id();
            let liens_enfants = h.liens_enfants.iter().filter_map(|props| {
                let &entite_id = ids.get(&props.entite_id)?;
                let mut props = props.clone();
                props.entite_id = entite_id;
                let mut chaine_valide = true;
                if let Some(chain) = props.chain_loo.as_mut() {
                    if deplacement {
                        chain.geometrie_invalidee = true;
                    }
                    for rec in &mut chain.records {
                        if let ArcProprietaireLoo::Entite(ancien) = rec.proprietaire {
                            if let Some(&nouveau) = ids.get(&ancien) {
                                rec.proprietaire = ArcProprietaireLoo::Entite(nouveau);
                            } else {
                                chaine_valide = false;
                            }
                        }
                    }
                }
                if !chaine_valide { props.chain_loo = None; }
                Some(props)
            }).collect();
            ids_heritages.insert(h.id, nid);
            self.heritages.push(Heritage {
                id: nid,
                loo_id: None,
                parent_id: parent,
                enfants,
                contrainte: h.contrainte,
                migration_rubriques: h.migration_rubriques,
                nom: h.nom.clone(),
                commentaire: h.commentaire.clone(),
                script_sql: h.script_sql.clone(),
                position: h.position,
                // Un héritage collé est nouveau : ne pas rejouer les dates source.
                slot1_loo: None,
                rect_loo: None,
                geometrie_loo_invalidee: h.geometrie_loo_invalidee || deplacement,
                slot2_csl1_loo: h.slot2_csl1_loo.clone(),
                liens_enfants,
            });
            sel.heritages.insert(nid);
        }
        for chain in &extrait.chaines_arc_uml_loo {
            let mut chain = chain.clone();
            if deplacement {
                // Toute chaîne collée peut dépendre d'une entité déplacée, y
                // compris sans propriétaire Heritage/Entite direct (Inconnu(0)).
                chain.geometrie_invalidee = true;
            }
            let mut valide = true;
            for rec in &mut chain.records {
                match rec.proprietaire {
                    ArcProprietaireLoo::Entite(ancien) => {
                        if let Some(&nouveau) = ids.get(&ancien) {
                            rec.proprietaire = ArcProprietaireLoo::Entite(nouveau);
                        } else {
                            valide = false;
                        }
                    }
                    ArcProprietaireLoo::Heritage(ancien) => {
                        if let Some(&nouveau) = ids_heritages.get(&ancien) {
                            rec.proprietaire = ArcProprietaireLoo::Heritage(nouveau);
                        } else {
                            valide = false;
                        }
                    }
                    ArcProprietaireLoo::Segment(_) | ArcProprietaireLoo::Inconnu(0) => {}
                    ArcProprietaireLoo::Triangle | ArcProprietaireLoo::Inconnu(_) => {
                        valide = false;
                    }
                }
            }
            if valide && proprietaires_chaine_presents(self, &chain) {
                self.chaines_arc_uml_loo.push(chain);
            }
        }
        Ok(sel)
    }
}

