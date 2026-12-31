//! État courant de l'éditeur : document, sélection, outil, vue et gestes en
//! cours. Responsabilité : données d'état et réinitialisation des outils.
//! Extrait de app.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::{Cible, Document, Outil, Selection};
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeGlisser {
    Rien,
    Deplacement,
    Marquee,
    /// Redimensionnement par une poignée de bord (gauche ou droite) de
    /// l'entité sélectionnée (seule les entités stockent leur largeur).
    Redimensionnement {
        cible: Cible,
        gauche: bool,
    },
    /// Déplacement d'un point de cassure d'un lien.
    /// `lien_id` = id du lien, `index` = position dans lien.points.
    Cassure {
        lien_id: u32,
        index: usize,
    },
}

/// État complet de l'éditeur.
pub struct Etat {
    pub doc: Document,
    /// Dernier contenu enregistré : référence pour l'état « modifications non enregistrées ».
    /// Distinct de `doc_sauvegarde`, qui sert uniquement à l'historique frame par frame.
    pub doc_enregistre: Document,
    pub selection: Selection,
    pub outil: Outil,
    /// Formalisme de visualisation (MCD / UML / MLD) — groupe « Formalisme » du ruban
    pub formalisme: crate::domain::model::Formalisme,
    pub grille_visible: bool,
    /// Affiche la colonne « type » des rubriques sur la feuille (comme Looping)
    pub voir_types: bool,
    /// Affiche la liste des rubriques dans les entités (case « Rubriques » de l'original)
    pub voir_rubriques: bool,
    /// Affiche les illustrations sur la feuille (case « Illustrations » de l'original)
    pub voir_illustrations: bool,
    /// Accroche les créations/déplacements sur la grille (magnétisme)
    pub aimantation: bool,
    /// Couleur de la grille (DIALOG_123 « Couleur de la grille »)
    pub grille_couleur: egui::Color32,
    /// Ouverture de la boîte de dialogue de configuration de la grille
    pub grille_config_ouvert: bool,
    /// Visibilité des sections du volet de droite (groupe « Propriétés » du ruban)
    pub voir_section_proprietes: bool,
    pub voir_section_mld: bool,
    pub voir_section_ldd: bool,
    pub menu_fichier_ouvert: bool,
    pub onglet: usize,
    pub zoom: f32,
    pub chemin: Option<std::path::PathBuf>,
    pub sale: bool,
    /// Mode sombre (thème de l'interface)
    pub sombre: bool,
    /// Outil Héritage : parent déjà choisi (cliquez ensuite les enfants)
    pub heritage_parent_courant: Option<u32>,
    /// Outil Lien : entité déjà choisie (cliquez ensuite l'association)
    pub lien_entite_courante: Option<u32>,
    /// Outil Contrainte : contrainte en cours de liaison (cliquez entités/assos pour lier)
    pub contrainte_courante: Option<u32>,
    /// Outils de tracé : point de départ du glissement en cours
    pub trace_depart: Option<egui::Pos2>,
    /// Outil Crayon : points accumulés pendant le glissement
    pub trace_points: Vec<[f32; 2]>,
    /// Outils Ligne/Flèche : tracé multi-clics en cours (chaque clic ajoute
    /// un sommet, double-clic ou glisser final termine, Échap annule)
    pub trace_clic_en_cours: bool,
    /// Origine du panoramique (position écran du point doc (0,0)).
    /// None = pas encore initialisée (on prend le coin du panneau central).
    /// La feuille est infinie mais reste confinée au panneau central.
    pub origine: Option<egui::Pos2>,
    /// Glisser en cours avec l'outil Sélection (déplacement ou rectangle)
    pub mode_glisser: ModeGlisser,
    /// Départ de la sélection rectangulaire (coordonnées document)
    pub marquee_depart: Option<egui::Pos2>,
    /// Position courante de la sélection rectangulaire
    pub marquee_courant: Option<egui::Pos2>,
    /// Dernier extrait copié (sert au bouton Coller du ruban)
    pub presse_papiers: Option<String>,
    /// Boîte de dialogue rétroconception ouverte
    pub retro_ouvert: bool,
    /// Texte SQL saisi dans la boîte de rétroconception
    pub retro_sql: String,
    /// Image recém créée en attente d'un chemin de fichier (id de l'illustration)
    pub image_chemin_en_attente: Option<u32>,
}

impl Default for Etat {
    fn default() -> Self {
        Self {
            doc: Document::neuf(),
            doc_enregistre: Document::neuf(),
            selection: Selection::default(),
            outil: Outil::Selection,
            formalisme: match std::env::var("TUXLOOP_FORMALISME").as_deref() {
                Ok("UML") | Ok("uml") => crate::domain::model::Formalisme::Uml,
                Ok("MLD") | Ok("mld") => crate::domain::model::Formalisme::Mld,
                _ => crate::domain::model::Formalisme::Mcd,
            },
            grille_visible: false,
            // comme l'original : les types de données ne s'affichent que si la
            // case « Types » est cochée (défaut : noms de rubriques seuls)
            voir_types: std::env::var("TUXLOOP_TYPES")
                .map(|v| v != "0")
                .unwrap_or(false),
            voir_rubriques: true,
            voir_illustrations: true,
            aimantation: false,
            grille_couleur: egui::Color32::from_rgb(200, 200, 200),
            grille_config_ouvert: false,
            voir_section_proprietes: true,
            voir_section_mld: true,
            voir_section_ldd: true,
            menu_fichier_ouvert: false,
            onglet: 0,
            zoom: std::env::var("TUXLOOP_ZOOM")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .map(|v| (v / 100.0).clamp(0.05, 8.0))
                .unwrap_or(1.0),
            chemin: None,
            sale: false,
            sombre: std::env::var("TUXLOOP_DARK").is_ok(),
            heritage_parent_courant: None,
            lien_entite_courante: None,
            contrainte_courante: None,
            trace_depart: None,
            trace_points: Vec::new(),
            trace_clic_en_cours: false,
            origine: None,
            mode_glisser: ModeGlisser::Rien,
            marquee_depart: None,
            marquee_courant: None,
            presse_papiers: None,
            retro_ouvert: false,
            retro_sql: String::new(),
            image_chemin_en_attente: None,
        }
    }
}

impl Etat {
    /// Change d'outil et réinitialise les états en cours
    pub fn choisir_outil(&mut self, o: Outil) {
        self.outil = o;
        self.heritage_parent_courant = None;
        self.lien_entite_courante = None;
        self.contrainte_courante = None;
        self.trace_depart = None;
        self.trace_points.clear();
        self.trace_clic_en_cours = false;
        self.mode_glisser = ModeGlisser::Rien;
        self.marquee_depart = None;
        self.marquee_courant = None;
    }

    /// Message contextuel de la barre d'état (indications pas-à-pas)
    pub fn indication(&self) -> String {
        match self.outil {
            Outil::Heritage => match self.heritage_parent_courant {
                None => "Héritage — Étape 1/2 : cliquez l'entité PARENTE (celle qui transmet ses rubriques).".into(),
                Some(p) => format!(
                    "Héritage — Étape 2/2 : parent = {}. Cliquez chaque entité ENFANT ; clic droit ou Échap pour terminer.",
                    self.doc.entite(p).map(|e| e.nom.as_str()).unwrap_or("?")
                ),
            },
            Outil::Lien => match self.lien_entite_courante {
                None => "Lien — Étape 1/2 : cliquez une ENTITÉ (elle portera la cardinalité).".into(),
                Some(e) => format!(
                    "Lien — Étape 2/2 : entité = {}. Cliquez maintenant l'ASSOCIATION à relier.",
                    self.doc.entite(e).map(|x| x.nom.as_str()).unwrap_or("?")
                ),
            },
            Outil::Ligne | Outil::Fleche if self.trace_clic_en_cours => format!(
                "Tracé en cours ({} sommet(s)) : cliquez pour ajouter un sommet ; double-clic ou clic droit pour terminer ; Échap pour annuler.",
                self.trace_points.len()
            ),
            o => o.indication().into(),
        }
    }
}
