//! domain/iogen/ — Génération du MLD textuel et du script LDD (SQL).
//! Règles de dérivation relevées dans analysis/sql-mld-report.md (section c)
//! et vérifiées sous Wine le 2026-12-27 (scratchpad/wine_fixture_current.png et
//! scratchpad/wine_looping1_original.png) :
//!   - association binaire dont un côté a une cardinalité max 1 : la clé de l'autre
//!     côté migre en FK dans la table du côté « max 1 » (absorption) ; NOT NULL si le
//!     côté récepteur est (1,1), contrainte UNIQUE (AK) si le côté source est max 1 ;
//!   - association n,n (ou n-aire) : table de correspondance portant les clés migrantes ;
//!   - association porteuse (rubriques propres) : table propre + FK de chaque entité liée ;
//!   - héritage migration=0 : sans identifiant propre, la clé du parent devient PK/FK ;
//!     avec identifiant propre, l'enfant garde sa PK et reçoit la FK parent (UNIQUE si X/XT) ;
//!   - les colonnes migrées conservent le type de la colonne source ;
//!   - collision avec une colonne native : ID<nom court> ; doublon de clés migrées :
//!     premier nom conservé, puis suffixes _1, _2 (IDTUTEUR, IDTUTEUR_1 sous Wine) ;
//!   - nom court = préfixe avant le premier « _ », avec repli sur le nom complet en cas
//!     de collision entre tables.
//! Limites documentées : migration=1 non observée ; cardinalité côté association ignorée ;
//! FK de tables de correspondance NOT NULL ; ordre topologique avec ordre du document
//! à égalité (conforme aux deux captures Looping1).
//! Découpage par responsabilité (refactoring SOLID 2026-12-27) :
//! - `sql`     : normalisation des noms et mapping des types SQL
//! - `derive`  : dérivation relationnelle
//! - `topo`    : tri topologique des tables
//! - `output`  : scripts LDD, MLD textuel et XML
//! - `view`    : vues MLD simplifiées pour le canvas

mod custom;
mod derive;
mod output;
mod sql;
mod topo;
mod view;

#[allow(unused_imports)]
pub use output::{
    mld_textuel, mld_xml, script_ldd, script_ldd_with_warnings, try_script_ldd,
};
#[allow(unused_imports)]
pub use sql::{normalise, type_sql};
#[allow(unused_imports)]
pub use view::{deriver_vue_mld, ColonneMldVue, FkMldVue, TableMldVue};
