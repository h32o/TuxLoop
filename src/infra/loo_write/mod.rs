//! infra/loo_write/ — Sérialiseur du format .loo de Looping 4.1 (version 51).
//! Écrit un fichier que l'application Looping originale sait rouvrir.
//! Format établi par rétro-ingénierie (voir ../analysis/ et ../scratchpad/spec-*.md) ;
//! les gabarits binaires dans loo_templates/ sont extraits de Looping1.loo :
//!   blob.bin             2188 o de réglages (version 51 en tête)
//!   base_*.bin           la base CDrawObj de 170 o de chaque classe (seul l'id
//!                        @+100 varie d'un record à l'autre, vérifié sur 161 records)
//!   card_element.bin     l'élément CUnParametre d'une étiquette de cardinalité
//!   elem_texte.bin       élément d'une rubrique texte (ex. INE VARCHAR(11))
//!   elem_entier.bin      élément d'une rubrique entière (ex. IDSTAGE INT)
//!   elem_date.bin        élément d'une rubrique date (ex. DATEDEBUT DATE)
//!   elem_contrainte.bin  élément portant la contrainte X/T/XT d'un héritage
//!   base_trait.bin, base_fleche.bin, base_rectangle.bin, base_ellipse.bin,
//!   base_crayon.bin      bases des illustrations (extraites d'illus.loo)
//!
//! Limits connues (v1) :
//!   - le blob de réglages est le gabarit fixe (couleurs/polices par défaut) ;
//!   - la cardinalité côté association suit la forme observée (étiquette sans
//!     élément) : seule 0,n est preservée à la réouverture ;
//!   - les styles des illustrations (largeur plume, couleur) sont écrits avec
//!     les valeurs par défaut observées (5, 0xC0C0C0) ; les noms d'illustrations
//!     sont régénérés pour les nouveaux objets ou sans texte original capturé.

//! Découpage par responsabilité (refactoring SOLID 2026-12-27) :
//! - `templates` : gabarits binaires extraits de fichiers Looping originaux
//! - `plan`      : écrivain little-endian et construction des records
//! - `serialize` : orchestration de la disposition finale du fichier
//! L'API publique `serialize` est ré-exportée à plat.

mod templates;
mod plan;
mod serialize;

pub use serialize::serialize;
// Construction de corps CDrawTexte partagée avec le parseur (réparation au
// chargement des références de textes manquantes des arcs de contrainte).
pub(crate) use plan::corps_texte_slot;
