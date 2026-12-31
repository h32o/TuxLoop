//! Création du document, identifiants, accesseurs et ajout d'objets.
use super::super::objets::*;
use super::super::types::*;
use super::Document;
use super::{default_couleurs_doc, default_arrondi_asso, default_hauteur_entete, default_hauteur_entete_uml, default_ombre_decalage};

impl Document {
    pub fn neuf() -> Self {
        Self {
            suivant_id: 1,
            version: 51,
            grille: 10,
            entites: Vec::new(),
            associations: Vec::new(),
            liens: Vec::new(),
            heritages: Vec::new(),
            chaines_arc_uml_loo: Vec::new(),
            illustrations: Vec::new(),
            script: String::new(),
            sgbd: SgbD::Generique,
            mode_sgbd_loo: None,
            parametres_loo: None,
            couleurs: default_couleurs_doc(),
            mode_mcd: 0,
            mode_uml: 0,
            arrondi_asso: default_arrondi_asso(),
            hauteur_entete: default_hauteur_entete(),
            hauteur_entete_uml: default_hauteur_entete_uml(),
            ombre_decalage: default_ombre_decalage(),
            notation: 0,
            blob_orig: None,
            zooms_orig: None,
        }
    }

    pub fn next_id(&mut self) -> u32 {
        let id = self.suivant_id;
        self.suivant_id += 1;
        id
    }

    /// Nom affiché pour le SGBD courant. Le nom custom vient du PARAM 0
    /// seulement tant que les paramètres décrivent encore le document.
    pub fn nom_sgbd(&self) -> String {
        if self.sgbd != SgbD::Custom {
            return self.sgbd.nom().to_string();
        }
        self.parametres_loo
            .as_ref()
            .filter(|p| p.sgbd_source == SgbD::Custom && p.script_source == self.script)
            .and_then(|p| p.valeurs.first())
            .filter(|nom| !nom.is_empty())
            .cloned()
            .unwrap_or_else(|| "Personnalisé".to_string())
    }

    /// Mode brut disponible dans les métadonnées ou dans le blob préservé.
    pub fn mode_sgbd_brut(&self) -> Option<i32> {
        self.mode_sgbd_loo.or_else(|| {
            self.blob_orig.as_ref().and_then(|blob| {
                if blob.len() >= 0x1c4 {
                    Some(i32::from_le_bytes([
                        blob[0x1c0], blob[0x1c1], blob[0x1c2], blob[0x1c3],
                    ]))
                } else {
                    None
                }
            })
        })
    }

    pub fn entite(&self, id: u32) -> Option<&Entite> {
        self.entites.iter().find(|e| e.id == id)
    }
    pub fn entite_mut(&mut self, id: u32) -> Option<&mut Entite> {
        self.entites.iter_mut().find(|e| e.id == id)
    }

    /// Hauteur de bande selon la classe de dessin (slot 71 de l'original) :
    /// 0x20 pour `CDrawEntiteUML`, sinon `CDrawEntite`. Ce choix ne dépend
    /// pas de la vue active.
    pub fn hauteur_entete_pour(&self, e: &Entite) -> i32 {
        if e.uml_loo.is_some() { self.hauteur_entete_uml } else { self.hauteur_entete }
    }

    pub fn association(&self, id: u32) -> Option<&Association> {
        self.associations.iter().find(|a| a.id == id)
    }
    pub fn association_mut(&mut self, id: u32) -> Option<&mut Association> {
        self.associations.iter_mut().find(|a| a.id == id)
    }

    /// Crée une entité et la sélectionne
    pub fn ajouter_entite(&mut self, x: f32, y: f32) -> u32 {
        let n = self.entites.len() + 1;
        let id = self.next_id();
        let rid = self.next_id();
        let e = Entite {
            id,
            nom: format!("Entité {n}"),
            commentaire: String::new(),
            x: x - 75.0,
            y: y - 11.0,
            largeur: 150.0,
            hauteur_stockee: None,
            uml_loo: None,
            slot2_csl1_loo: None,
            textes_loo: None,
            rubriques: vec![Rubrique::nouveau(rid, "Ident", TypeRubrique::Entier, true)],
        };
        self.entites.push(e);
        id
    }

    pub fn ajouter_association(&mut self, x: f32, y: f32) -> u32 {
        let n = self.associations.len() + 1;
        let id = self.next_id();
        self.associations.push(Association {
            id,
            nom: format!("Association {n}"),
            commentaire: String::new(),
            x: x - 60.0,
            y: y - 20.0,
            largeur: 120.0,
            hauteur: 40.0,
            rubriques: Vec::new(),
            marge: 10,
            flag_rendu: 0,
            slot2_csl1_loo: None,
            textes_loo: None,
        });
        id
    }

    pub fn ajouter_lien(&mut self, entite_id: u32, association_id: u32) -> u32 {
        let id = self.next_id();
        self.liens.push(Lien {
            id,
            entite_id,
            association_id,
            card_entite: Cardinalite::UnN,
            card_asso: Cardinalite::ZeroN,
            points: Vec::new(),
            role_libelle: String::new(),
            role_afficher: false,
            identifiant_relatif: false,
            card_min: None,
            card_max: None,
            suffixer_cles: false,
            renommer_cle: false,
            lissage: false,
            layout_loo: None,
            chain_loo: None,
        });
        id
    }

    /// Héritage : le parent d'abord, puis les enfants au fil des clics.
    /// Réutilise le groupe existant si on re-clique le même parent.
    pub fn heritage_parent(&mut self, parent_id: u32) -> u32 {
        if let Some(h) = self.heritages.iter().find(|h| h.parent_id == parent_id) {
            return h.id;
        }
        let id = self.next_id();
        self.heritages.push(Heritage {
            id,
            loo_id: None,
            parent_id,
            enfants: Vec::new(),
            contrainte: ContrainteHeritage::Aucune,
            migration_rubriques: false,
            nom: String::new(),
            commentaire: String::new(),
            script_sql: String::new(),
            position: 0,
            slot1_loo: None,
            rect_loo: None,
            geometrie_loo_invalidee: false,
            slot2_csl1_loo: None,
            liens_enfants: Vec::new(),
        });
        id
    }

    pub fn heritage_ajouter_enfant(&mut self, heritage_id: u32, enfant_id: u32) {
        if let Some(h) = self.heritages.iter_mut().find(|h| h.id == heritage_id) {
            if enfant_id != h.parent_id && !h.enfants.contains(&enfant_id) {
                h.enfants.push(enfant_id);
                h.invalider_semantique_loo();
            }
        }
    }
}

