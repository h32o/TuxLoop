//! Types énumérés du modèle : types de rubriques, cardinalités, formalismes,
//! SGBD. Responsabilité : vocabulaire métier partagé par tout le modèle.
//! Extrait de model.rs le 2026-12-27 (refactoring SOLID, découpage par
//! responsabilité ; les chemins `domain::model::X` sont préservés par les
//! ré-exports de mod.rs).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeRubrique {
    TexteAsciiVariable,
    TexteAsciiFixe,
    TexteAsciiVolumineux,
    TexteUnicodeVariable,
    TexteUnicodeFixe,
    Binaire,
    Entier,
    Decimal,
    Reel,
    Monetaire,
    Compteur,
    Date,
    Heure,
    DateHeure,
    Booleen,
    Xml,
}

impl TypeRubrique {
    /// Libellé affiché dans l'interface (comme la liste déroulante de Looping)
    pub fn libelle(&self) -> &'static str {
        match self {
            Self::TexteAsciiVariable => "Caractères ASCII — Variable",
            Self::TexteAsciiFixe => "Caractères ASCII — Fixe",
            Self::TexteAsciiVolumineux => "Caractères ASCII — Volumineux",
            Self::TexteUnicodeVariable => "Caractères Unicode — Variable",
            Self::TexteUnicodeFixe => "Caractères Unicode — Fixe",
            Self::Binaire => "Binaire",
            Self::Entier => "Entier",
            Self::Decimal => "Décimal",
            Self::Reel => "Réel",
            Self::Monetaire => "Monétaire",
            Self::Compteur => "Compteur",
            Self::Date => "Date",
            Self::Heure => "Heure",
            Self::DateHeure => "Date-Heure",
            Self::Booleen => "Booléen",
            Self::Xml => "Xml",
        }
    }

    /// Toutes les valeurs, dans l'ordre de la liste Looping
    pub const TOUS: &'static [TypeRubrique] = &[
        Self::TexteAsciiVariable,
        Self::TexteAsciiFixe,
        Self::TexteAsciiVolumineux,
        Self::TexteUnicodeVariable,
        Self::TexteUnicodeFixe,
        Self::Binaire,
        Self::Entier,
        Self::Decimal,
        Self::Reel,
        Self::Monetaire,
        Self::Compteur,
        Self::Date,
        Self::Heure,
        Self::DateHeure,
        Self::Booleen,
        Self::Xml,
    ];

    /// Taille éditable ?
    pub fn avec_taille(&self) -> bool {
        matches!(
            self,
            Self::TexteAsciiVariable
                | Self::TexteAsciiFixe
                | Self::TexteUnicodeVariable
                | Self::TexteUnicodeFixe
                | Self::Decimal
                | Self::Monetaire
        )
    }

    /// Texte à longueur fixe (CHAR/NCHAR) : dans l'élément .loo, la taille se
    /// lit au champ 31 (mem 0x64) et non au champ 34 — vérifié sous Wine avec
    /// MCD.loo : `country` a c31=2, c34=50 et l'original affiche CHAR(2),
    /// tandis que les VARCHAR lisent bien le champ 34 (INE VARCHAR(11) avec
    /// c31=50, c34=11).
    pub fn est_fixe(&self) -> bool {
        matches!(self, Self::TexteAsciiFixe | Self::TexteUnicodeFixe)
    }

    /// Taille par défaut
    pub fn taille_defaut(&self) -> Option<u32> {
        match self {
            Self::TexteAsciiVariable | Self::TexteAsciiFixe => Some(50),
            Self::TexteUnicodeVariable | Self::TexteUnicodeFixe => Some(50),
            Self::Decimal => Some(10),
            Self::Monetaire => Some(15),
            _ => None,
        }
    }

    /// Libellé court façon Looping (colonne type de la feuille) : VARCHAR(50), INT, CHAR(2)…
    pub fn affiche_court(&self, taille: Option<u32>) -> String {
        match self {
            Self::TexteAsciiVariable => format!("VARCHAR({})", taille.unwrap_or(50)),
            Self::TexteAsciiFixe => format!("CHAR({})", taille.unwrap_or(1)),
            Self::TexteAsciiVolumineux => "TEXT".into(),
            Self::TexteUnicodeVariable => format!("NVARCHAR({})", taille.unwrap_or(50)),
            Self::TexteUnicodeFixe => format!("NCHAR({})", taille.unwrap_or(1)),
            Self::Binaire => "BINARY".into(),
            Self::Entier => "INT".into(),
            Self::Decimal => format!("DECIMAL({})", taille.unwrap_or(10)),
            Self::Reel => "FLOAT".into(),
            Self::Monetaire => format!("MONEY({})", taille.unwrap_or(15)),
            Self::Compteur => "COUNTER".into(),
            Self::Date => "DATE".into(),
            Self::Heure => "TIME".into(),
            Self::DateHeure => "DATETIME".into(),
            Self::Booleen => "BIT".into(),
            Self::Xml => "XML".into(),
        }
    }

    /// Reconstitue le type depuis les codes numériques du fichier .loo
    /// (champ type de l'élément : 0=texte, 1=entier, 2=date… ; var : 1=variable, 0=fixe)
    pub fn depuis_codes(type_code: i32, var: i32, taille: i32) -> (TypeRubrique, Option<u32>) {
        let t = taille.max(0) as u32;
        match type_code {
            0 if var == 0 => (Self::TexteAsciiFixe, Some(t.max(1))),
            0 => (Self::TexteAsciiVariable, Some(t.max(1))),
            1 => (Self::Entier, None),
            2 => (Self::Date, None),
            3 => (Self::DateHeure, None),
            4 => (Self::Heure, None),
            5 => (Self::Booleen, None),
            6 => (Self::Compteur, None),
            7 => (Self::Reel, None),
            8 => (Self::Decimal, Some(t.max(1))),
            9 => (Self::Monetaire, Some(t.max(1))),
            10 => (Self::Binaire, None),
            _ => (Self::TexteAsciiVariable, Some(t.max(1))),
        }
    }
}

/// Cardinalité d'un lien, à une extrémité
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Cardinalite {
    #[default]
    ZeroUn,      // 0,1
    UnUn,        // 1,1
    ZeroN,       // 0,n
    UnN,         // 1,n
}

impl Cardinalite {
    /// Libellé façon Looping (sur la feuille) : « 0,1 », « 1,n »…
    pub fn affiche(&self) -> &'static str {
        match self {
            Self::ZeroUn => "0,1",
            Self::UnUn => "1,1",
            Self::ZeroN => "0,n",
            Self::UnN => "1,n",
        }
    }
    /// Libellé façon UML (multiplicité) : « 0..1 », « 1 », « * », « 1..* »
    pub fn affiche_uml(&self) -> &'static str {
        match self {
            Self::ZeroUn => "0..1",
            Self::UnUn => "1",
            Self::ZeroN => "*",
            Self::UnN => "1..*",
        }
    }
    pub const TOUS: &'static [Cardinalite] = &[Self::ZeroUn, Self::UnUn, Self::ZeroN, Self::UnN];
    /// Reconstitue depuis le code numérique du .loo (champ élément du label : 0..3)
    pub fn depuis_code(c: i32) -> Cardinalite {
        match c {
            1 => Self::UnUn,
            2 => Self::ZeroN,
            3 => Self::UnN,
            _ => Self::ZeroUn,
        }
    }
}

/// Formalisme de visualisation (groupe « Formalisme » du ruban de l'original).
/// Change le rendu de la feuille sans modifier les données du document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Formalisme {
    #[default]
    Mcd,
    Uml,
    Mld,
}

/// SGBD cible pour la génération du script LDD (groupe « SGBD cible » de l'original).
/// Détermine les noms de types SQL utilisés dans le script généré.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SgbD {
    #[default]
    Generique,
    MySQL,
    MariaDB,
    PostgreSQL,
    SQLite,
    SqlServer,
    Oracle,
    Access,
    Sybase,
    DB2,
    /// Mode 0x14 de l'original : les types sont lus dans les paramètres
    /// personnalisés de l'en-tête .loo.
    Custom,
}

impl SgbD {
    pub const TOUS: &'static [SgbD] = &[
        Self::Generique, Self::MySQL, Self::MariaDB, Self::PostgreSQL,
        Self::SQLite, Self::SqlServer, Self::Oracle, Self::Access,
        Self::Sybase, Self::DB2, Self::Custom,
    ];

    pub fn nom(&self) -> &'static str {
        match self {
            Self::Generique => "Générique",
            Self::MySQL => "MySQL",
            Self::MariaDB => "MariaDB",
            Self::PostgreSQL => "PostgreSQL",
            Self::SQLite => "SQLite",
            Self::SqlServer => "SQL Server",
            Self::Oracle => "Oracle",
            Self::Access => "Access",
            Self::Sybase => "Sybase",
            Self::DB2 => "DB2",
            Self::Custom => "Personnalisé",
        }
    }

    /// Traduit le mode stocké dans le blob original. Les modes 9 à 19 sont
    /// le repli Access de l'original. None préserve une valeur inconnue comme
    /// telle au lieu de la confondre avec le Générique synthétique du port.
    pub fn depuis_mode(mode: i32) -> Option<Self> {
        match mode {
            0 => Some(Self::Access),
            1 => Some(Self::MySQL),
            2 => Some(Self::Oracle),
            3 => Some(Self::PostgreSQL),
            4 => Some(Self::SqlServer),
            5 => Some(Self::Sybase),
            6 => Some(Self::DB2),
            7 => Some(Self::MariaDB),
            8 => Some(Self::SQLite),
            9..=19 => Some(Self::Access),
            20 => Some(Self::Custom),
            _ => None,
        }
    }

    /// Mode à écrire pour une sélection nommée. Générique n'a pas de
    /// équivalent original et doit être traité avec un avertissement.
    pub fn mode_original(&self) -> Option<i32> {
        match self {
            Self::Generique => None,
            Self::Access => Some(0),
            Self::MySQL => Some(1),
            Self::Oracle => Some(2),
            Self::PostgreSQL => Some(3),
            Self::SqlServer => Some(4),
            Self::Sybase => Some(5),
            Self::DB2 => Some(6),
            Self::MariaDB => Some(7),
            Self::SQLite => Some(8),
            Self::Custom => Some(20),
        }
    }
}
