//! Document : conteneur racine du modèle et opérations d'édition
//! (déplacement, alignement, ordre Z, extraire/coller, boîte de cible).
//! Responsabilité : agrégat racine et commandes sur l'agrégat.
//! Extrait de model.rs le 2026-12-27 (refactoring SOLID).

use serde::{Deserialize, Serialize};
use super::objets::*;
use super::types::*;

/// Le document complet (équivalent de LoopingDoc)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub suivant_id: u32,
    #[serde(default)]
    pub version: u32,
    #[serde(default = "default_grille")]
    pub grille: u32,
    pub entites: Vec<Entite>,
    pub associations: Vec<Association>,
    pub liens: Vec<Lien>,
    pub heritages: Vec<Heritage>,
    /// Chaînes CDrawArcHeritageUML autonomes, préservées lors d'un simple
    /// aller-retour fichier. Elles ne définissent pas la vue active (MCD au chargement).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chaines_arc_uml_loo: Vec<ArcChainLoo>,
    #[serde(default)]
    pub illustrations: Vec<Illustration>,
    #[serde(default)]
    pub script: String,
    /// SGBD cible pour la génération LDD
    #[serde(default)]
    pub sgbd: SgbD,
    /// Mode SGBD brut lu dans le blob original (blob+0x1c0). Conservé
    /// séparément de la sélection nommée pour préserver les replis 9..19 et
    /// les valeurs inconnues sans les convertir silencieusement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_sgbd_loo: Option<i32>,
    /// Liste et paramètres de l'en-tête .loo récent, conservés tant que le
    /// script et le SGBD ne changent pas. None = document neuf, ancien
    /// en-tête ou ancien JSON sans ces métadonnées.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parametres_loo: Option<ParametresLoo>,
    /// Couleurs du document lues du blob .loo (0x18+0x24 etc.).
    /// Format : [r, g, b]. Valeurs par défaut = palette « clair » de l'original.
    /// REA 2026-12-27 : scratchpad/rea-themes-findings.md §4.
    #[serde(default = "default_couleurs_doc")]
    pub couleurs: CouleursDoc,
    /// Mode de formalisme MCD (blob+0x454, mem m_7c0).
    /// 0=Standard, 1=Flèche pour DF, 2=Asso simplifiée.
    /// REA 2026-12-27 : scratchpad/rea-formalism-modes-findings.md §2.
    #[serde(default)]
    pub mode_mcd: i32,
    /// Mode de formalisme UML (blob+0x714, mem m_a80).
    /// 0=Standard, 1=Simplifié.
    /// REA 2026-12-27 : scratchpad/rea-formalism-modes-findings.md §3.
    #[serde(default)]
    pub mode_uml: i32,
    /// Rayons d'arrondi du RoundRect des associations (blob+0x1C8/+0x1CC =
    /// mem m_534/m_538, défaut 60×60). Au-delà de la demi-dimension, le
    /// RoundRect GDI dégénère en ellipse/capsule.
    /// REA 2026-12-27 : scratchpad/rea-render-relation-findings.md.
    #[serde(default = "default_arrondi_asso")]
    pub arrondi_asso: [i32; 2],
    /// Hauteur de la bande d'en-tête des entités (blob+0x1C4 = mem m_530,
    /// défaut 30). REA 2026-12-27 : rea-render-entite-findings.md §2.
    #[serde(default = "default_hauteur_entete")]
    pub hauteur_entete: i32,
    /// Hauteur de la bande des `CDrawEntiteUML` (blob+0x6A8 = mem m_a14,
    /// défaut 30). À la lecture, l'original utilise 30 avant la version 35,
    /// puis applique le plancher m_538/2. Les `CDrawEntite` ordinaires
    /// conservent `hauteur_entete`, y compris dans la vue UML.
    #[serde(default = "default_hauteur_entete_uml")]
    pub hauteur_entete_uml: i32,
    /// Décalage de l'ombre portée (blob+0x1E4 = mem m_550, défaut 5 ;
    /// l'original décale de m_8+1 = 6 px). REA 2026-12-27.
    #[serde(default = "default_ombre_decalage")]
    pub ombre_decalage: i32,
    /// Notation des extrémités de liens (blob+0x6B4 = mem m_a20) :
    /// 0='Flèche DF' (libellé ruban « Standard »), 1="Crow's foot".
    /// Appliquée dans le chemin MLD du calculateur de cardinalités.
    /// REA 2026-12-27 : scratchpad/rea-notation-mld-findings.md.
    #[serde(default)]
    pub notation: i32,
    /// Blob de réglages original (2188 octets lus @0x18), conservé tel quel pour
    /// que l'écriture ne perde aucun réglage non géré par le port (couleurs
    /// d'héritage, notation Crow's foot m_a20, hauteurs, polices, etc.).
    /// L'écrivain part de ce blob et ne patche que les champs gérés.
    /// None = document nouveau → gabarit par défaut.
    /// REA 2026-12-27 : bug de perte de données confirmé par
    /// scratchpad/blob_roundtrip_check.py (m_a20 1→0, couleurs héritage, m_7c8…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blob_orig: Option<Vec<u8>>,
    /// Quatre entiers de zoom lus à 0x8a4, juste après le blob. Les captures
    /// original-Wine à 50, 100 et 119 % correspondent aux deux premières valeurs.
    /// La répartition exacte des quatre emplacements reste à établir : ils sont
    /// conservés bruts. None = document nouveau (200, 200, 100, 100).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zooms_orig: Option<[i32; 4]>,
}

/// Paramètres sérialisés dans l'en-tête .loo, avec l'état sémantique qui
/// conditionne leur rejeu. Les empreintes évitent d'appliquer des réglages
/// obsolètes après une modification du script ou du SGBD cible.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParametresLoo {
    pub liste: Vec<String>,
    pub valeurs: Vec<String>,
    pub script_source: String,
    pub sgbd_source: SgbD,
}

/// Vérifie les propriétaires externes d'une chaîne UML autonome.
/// Les références internes aux segments restent locales à la chaîne.
fn proprietaires_chaine_presents(doc: &Document, chain: &ArcChainLoo) -> bool {
    chain.records.iter().all(|rec| match rec.proprietaire {
        ArcProprietaireLoo::Entite(id) => doc.entites.iter().any(|e| e.id == id),
        ArcProprietaireLoo::Heritage(id) => doc.heritages.iter().any(|h| h.id == id),
        ArcProprietaireLoo::Segment(_) | ArcProprietaireLoo::Inconnu(0) => true,
        ArcProprietaireLoo::Triangle | ArcProprietaireLoo::Inconnu(_) => false,
    })
}

/// Couleurs du canvas stockées dans le blob .loo (offsets Relatifs au blob @0x18).
/// REA 2026-12-27 : scratchpad/rea-themes-findings.md §4.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CouleursDoc {
    /// Fond de feuille (blob+0x24, défaut #F0F0F0)
    pub fond_feuille: [u8; 3],
    /// Remplissage entité (blob+0x28, défaut #FFFF80)
    pub fond_entite: [u8; 3],
    /// Remplissage association (blob+0x2C, défaut #00FFFF)
    pub fond_assoc: [u8; 3],
    /// En-tête d'entité (blob+0x698, défaut #FFDF80)
    pub fond_entete: [u8; 3],
    /// Remplissage héritage (blob+0x444 = mem m_7b0 ; varie selon les fichiers :
    /// #E0E080 dans cassure_example.loo, #C0C000 dans mcd.loo).
    /// REA 2026-12-27 : scratchpad/rea-render-entite-findings.md §5.4.
    #[serde(default = "default_fond_heritage")]
    pub fond_heritage: [u8; 3],
    /// Couleur de l'ombre portée (blob+0x1E8 = mem m_554, défaut #C0C0C0).
    /// REA 2026-12-27 : scratchpad/rea-render-entite-findings.md §2.
    #[serde(default = "default_ombre")]
    pub ombre: [u8; 3],
}

fn default_fond_heritage() -> [u8; 3] { [0xC0, 0xC0, 0x00] }
fn default_ombre() -> [u8; 3] { [0xC0, 0xC0, 0xC0] }

pub fn default_couleurs_doc() -> CouleursDoc {
    CouleursDoc {
        fond_feuille: [0xF0, 0xF0, 0xF0],
        fond_entite: [0xFF, 0xFF, 0x80],
        fond_assoc: [0x00, 0xFF, 0xFF],
        fond_entete: [0xFF, 0xDF, 0x80],
        fond_heritage: default_fond_heritage(),
        ombre: default_ombre(),
    }
}

fn default_grille() -> u32 { 10 }
fn default_arrondi_asso() -> [i32; 2] { [60, 60] }
fn default_hauteur_entete() -> i32 { 30 }
fn default_hauteur_entete_uml() -> i32 { 30 }
fn default_ombre_decalage() -> i32 { 5 }


mod acces;
mod geometrie;
mod edition;
mod presse_papiers;
mod courbe;

pub use courbe::courbe_lisse;
