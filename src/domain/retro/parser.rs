//! Analyse SQL : tables, colonnes, contraintes et conversion des types.
//! Extrait de domain/retro.rs le 2026-12-27 (refactoring SOLID).

use crate::domain::model::TypeRubrique;

/// Une colonne extraite d'un CREATE TABLE.
#[derive(Debug, Clone)]
pub(crate) struct ColonneSql {
    pub(crate) nom: String,
    pub(crate) type_sql: String,
    pub(crate) taille: Option<u32>,
    pub(crate) not_null: bool,
}

/// Une clé étrangère extraite d'un CREATE TABLE.
#[derive(Debug, Clone)]
pub(crate) struct FkSql {
    pub(crate) cols: Vec<String>,
    pub(crate) table_ref: String,
    pub(crate) cols_ref: Vec<String>,
    /// Nom de la contrainte FK (ex: ENSEIGNANT_TUTEUR_FK) — utilisé pour
    /// nommer l'association de manière plus significative.
    pub(crate) nom_contrainte: Option<String>,
}

/// Une table extraite d'un CREATE TABLE.
#[derive(Debug, Clone)]
pub(crate) struct TableSql {
    pub(crate) nom: String,
    pub(crate) cols: Vec<ColonneSql>,
    pub(crate) pk: Vec<String>,
    pub(crate) fks: Vec<FkSql>,
    pub(crate) uniques: Vec<Vec<String>>,
}

/// Convertit un type SQL en TypeRubrique + taille.
pub(crate) fn type_depuis_sql(type_sql: &str) -> (TypeRubrique, Option<u32>) {
    let upper = type_sql.to_uppercase();
    // Extrait la taille entre parenthèses : VARCHAR(50) → 50
    let taille = extract_taille(&upper);
    if upper.starts_with("VARCHAR") || upper.starts_with("CHAR") && !upper.starts_with("CHARACTER") {
        if upper.starts_with("CHAR") && !upper.starts_with("VARCHAR") {
            (TypeRubrique::TexteAsciiFixe, Some(taille.unwrap_or(1)))
        } else {
            (TypeRubrique::TexteAsciiVariable, Some(taille.unwrap_or(50)))
        }
    } else if upper.starts_with("NVARCHAR") || upper.starts_with("NCHAR") {
        if upper.starts_with("NCHAR") && !upper.starts_with("NVARCHAR") {
            (TypeRubrique::TexteUnicodeFixe, Some(taille.unwrap_or(1)))
        } else {
            (TypeRubrique::TexteUnicodeVariable, Some(taille.unwrap_or(50)))
        }
    } else if upper.starts_with("TEXT") || upper.starts_with("LONGTEXT") || upper.starts_with("MEDIUMTEXT") {
        (TypeRubrique::TexteAsciiVolumineux, None)
    } else if upper.starts_with("INT") || upper.starts_with("INTEGER") || upper.starts_with("SMALLINT")
        || upper.starts_with("BIGINT") || upper.starts_with("TINYINT")
    {
        (TypeRubrique::Entier, None)
    } else if upper.starts_with("DECIMAL") || upper.starts_with("NUMERIC") {
        (TypeRubrique::Decimal, Some(taille.unwrap_or(10)))
    } else if upper.starts_with("FLOAT") || upper.starts_with("REAL") || upper.starts_with("DOUBLE") {
        (TypeRubrique::Reel, None)
    } else if upper.starts_with("MONEY") || upper.starts_with("SMALLMONEY") {
        (TypeRubrique::Monetaire, Some(taille.unwrap_or(15)))
    } else if upper.starts_with("DATE") && !upper.starts_with("DATETIME") {
        (TypeRubrique::Date, None)
    } else if upper.starts_with("TIME") && !upper.starts_with("DATETIME") {
        (TypeRubrique::Heure, None)
    } else if upper.starts_with("DATETIME") || upper.starts_with("TIMESTAMP") {
        (TypeRubrique::DateHeure, None)
    } else if upper.starts_with("BIT") || upper.starts_with("BOOL") {
        (TypeRubrique::Booleen, None)
    } else if upper.starts_with("BINARY") || upper.starts_with("IMAGE") || upper.starts_with("BLOB")
        || upper.starts_with("VARBINARY")
    {
        (TypeRubrique::Binaire, None)
    } else if upper.starts_with("XML") {
        (TypeRubrique::Xml, None)
    } else {
        // Type inconnu : texte variable par défaut
        (TypeRubrique::TexteAsciiVariable, Some(50))
    }
}

/// Extrait la taille entre parenthèses : "VARCHAR(50)" → Some(50).
fn extract_taille(s: &str) -> Option<u32> {
    let start = s.find('(')?;
    let end = s.find(')')?;
    if end <= start {
        return None;
    }
    s[start + 1..end].trim().parse().ok()
}

/// Parse un script SQL complet en liste de tables.
/// Supporte CREATE TABLE et ALTER TABLE ADD CONSTRAINT.
pub fn parse_sql(script: &str) -> Vec<TableSql> {
    let mut tables: Vec<TableSql> = Vec::new();
    // Normalise les fins de ligne et découpe en instructions
    let normalized = script.replace("\r\n", "\n").replace('\r', "\n");
    let mut current = String::new();
    let mut in_create = false;
    let mut paren_depth = 0;

    for line in normalized.lines() {
        let trimmed = line.trim();
        // Ignore les commentaires
        if trimmed.starts_with("--") || trimmed.is_empty() {
            continue;
        }
        let upper = trimmed.to_uppercase();
        if upper.starts_with("CREATE TABLE") {
            in_create = true;
            current = trimmed.to_string();
            paren_depth = trimmed.matches('(').count() as i32 - trimmed.matches(')').count() as i32;
            if paren_depth <= 0 {
                if let Some(t) = parse_create_table(&current) {
                    tables.push(t);
                }
                in_create = false;
                current.clear();
            }
            continue;
        }
        if upper.starts_with("ALTER TABLE") {
            // ALTER TABLE nom ADD CONSTRAINT ... (peut tenir sur une ligne)
            parse_alter_table(trimmed, &mut tables);
            continue;
        }
        if in_create {
            current.push('\n');
            current.push_str(trimmed);
            paren_depth += trimmed.matches('(').count() as i32 - trimmed.matches(')').count() as i32;
            if paren_depth <= 0 {
                if let Some(t) = parse_create_table(&current) {
                    tables.push(t);
                }
                in_create = false;
                current.clear();
            }
        }
    }
    tables
}

/// Extrait le nom d'une contrainte : "CONSTRAINT mon_nom FOREIGN KEY..." → Some("mon_nom")
fn extract_nom_contrainte(s: &str) -> Option<String> {
    let upper = s.to_uppercase();
    let pos = upper.find("CONSTRAINT")? + "CONSTRAINT".len();
    let rest = s[pos..].trim();
    let (nom, _) = extract_identifier(rest)?;
    Some(nom)
}

/// Parse un ALTER TABLE ... ADD CONSTRAINT et fusionne dans la table existante.
fn parse_alter_table(stmt: &str, tables: &mut Vec<TableSql>) {
    let upper = stmt.to_uppercase();
    let start = match upper.find("ALTER TABLE") {
        Some(p) => p + "ALTER TABLE".len(),
        None => return,
    };
    let rest = stmt[start..].trim();
    // Nom de la table
    let Some((nom_table, after_nom)) = extract_identifier(rest) else { return };
    let after_nom_upper = after_nom.to_uppercase();
    // Cherche ADD CONSTRAINT ou ADD PRIMARY KEY / FOREIGN KEY / UNIQUE
    let constraint_pos = after_nom_upper.find("ADD");
    let Some(cpos) = constraint_pos else { return };
    let constraint_part = &after_nom[cpos..];
    // Trouve la table cible (recherche insensible à la casse)
    let nom_upper = nom_table.to_uppercase();
    let Some(table) = tables.iter_mut().find(|t| t.nom.to_uppercase() == nom_upper) else {
        return;
    };
    // Parse la contrainte comme si c'était dans un CREATE TABLE
    let c_upper = constraint_part.to_uppercase();
    if c_upper.contains("PRIMARY KEY") {
        if let Some(cols) = extract_parenthesized_list(constraint_part, "PRIMARY KEY") {
            table.pk = cols;
        }
    } else if c_upper.contains("FOREIGN KEY") {
        if let Some(cols) = extract_parenthesized_list(constraint_part, "FOREIGN KEY") {
            if let Some(ref_pos) = c_upper.find("REFERENCES") {
                let ref_part = &constraint_part[ref_pos + "REFERENCES".len()..];
                if let Some((table_ref, after_ref)) = extract_identifier(ref_part.trim()) {
                    let cols_ref = extract_parenthesized_list(after_ref, "")
                        .unwrap_or_default();
                    let nom_contrainte = extract_nom_contrainte(constraint_part);
                    table.fks.push(FkSql {
                        cols,
                        table_ref,
                        cols_ref,
                        nom_contrainte,
                    });
                }
            }
        }
    } else if c_upper.contains("UNIQUE") {
        if let Some(cols) = extract_parenthesized_list(constraint_part, "UNIQUE") {
            table.uniques.push(cols);
        }
    }
}

/// Parse une instruction CREATE TABLE complète.
fn parse_create_table(stmt: &str) -> Option<TableSql> {
    let upper = stmt.to_uppercase();
    let start = upper.find("CREATE TABLE")? + "CREATE TABLE".len();
    let rest = stmt[start..].trim();
    // Nom de la table (peut être entre guillemets ou crochets)
    let (nom, after_nom) = extract_identifier(rest)?;
    // Trouve le corps entre parenthèses
    let open = after_nom.find('(')?;
    let close = after_nom.rfind(')')?;
    if close <= open {
        return None;
    }
    let body = &after_nom[open + 1..close];

    let mut table = TableSql {
        nom,
        cols: Vec::new(),
        pk: Vec::new(),
        fks: Vec::new(),
        uniques: Vec::new(),
    };

    // Découpe le corps en éléments séparés par des virgules (hors parenthèses)
    for item in split_top_level(body, ',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let item_upper = item.to_uppercase();
        if item_upper.starts_with("CONSTRAINT") || item_upper.starts_with("PRIMARY KEY")
            || item_upper.starts_with("FOREIGN KEY") || item_upper.starts_with("UNIQUE")
        {
            parse_constraint(item, &mut table);
        } else {
            // Colonne : nom type [NOT NULL]
            if let Some(col) = parse_column(item) {
                table.cols.push(col);
            }
        }
    }
    Some(table)
}

/// Extrait un identifiant (éventuellement entre guillemets/crochets).
/// Supprime les qualificateurs de schéma (dbo.Table → Table, public.Table → Table).
fn extract_identifier(s: &str) -> Option<(String, &str)> {
    let s = s.trim();
    // Détecte un qualificateur de schéma : mot.point.mot
    // On cherche le DERNIER point avant tout espace/parenthèse
    let first_token_end = s.find(|c: char| c.is_whitespace() || c == '(').unwrap_or(s.len());
    let first_token = &s[..first_token_end];
    if let Some(dot_pos) = first_token.rfind('.') {
        // Il y a un schéma : on saute tout jusqu'au dernier point
        let after_schema = &s[dot_pos + 1..];
        return extract_identifier(after_schema).map(|(name, r)| {
            let offset = dot_pos + 1 + (after_schema.len() - r.len());
            (name, &s[offset..])
        });
    }
    // Pas de schéma : extraction normale
    if s.starts_with('"') || s.starts_with('[') || s.starts_with('`') {
        let close_char = match s.chars().next()? {
            '"' => '"',
            '[' => ']',
            '`' => '`',
            _ => return None,
        };
        let end = s[1..].find(close_char)? + 1;
        Some((s[1..end].to_string(), &s[end + 1..]))
    } else {
        let end = s.find(|c: char| c.is_whitespace() || c == '(').unwrap_or(s.len());
        if end == 0 {
            None
        } else {
            Some((s[..end].to_string(), &s[end..]))
        }
    }
}

/// Découpe une chaîne aux séparateurs de niveau supérieur (hors parenthèses).
fn split_top_level(s: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            parts.push(&s[start..i]);
            start = i + 1;
        }
    }
    if start < s.len() {
        parts.push(&s[start..]);
    }
    parts
}

/// Parse une définition de colonne : "nom TYPE[(taille)] [NOT NULL]".
fn parse_column(item: &str) -> Option<ColonneSql> {
    let (nom, rest) = extract_identifier(item)?;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    // Le type est le premier mot (éventuellement avec parenthèses)
    // Trouve le premier espace hors parenthèses
    let mut depth = 0;
    let mut type_end = rest.len();
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ' ' | '\t' if depth == 0 => {
                type_end = i;
                break;
            }
            _ => {}
        }
    }
    let type_sql = rest[..type_end].trim().to_string();
    let after_type = rest[type_end..].trim().to_uppercase();
    let not_null = after_type.contains("NOT NULL");
    let (type_r, taille) = type_depuis_sql(&type_sql);
    let _ = type_r; // utilité : validation du type
    Some(ColonneSql {
        nom,
        type_sql,
        taille,
        not_null,
    })
}

/// Parse une contrainte : PRIMARY KEY, FOREIGN KEY, UNIQUE.
fn parse_constraint(item: &str, table: &mut TableSql) {
    let upper = item.to_uppercase();
    if upper.contains("PRIMARY KEY") {
        if let Some(cols) = extract_parenthesized_list(item, "PRIMARY KEY") {
            table.pk = cols;
        }
    } else if upper.contains("FOREIGN KEY") {
        if let Some(cols) = extract_parenthesized_list(item, "FOREIGN KEY") {
            // Cherche REFERENCES table (cols)
            if let Some(ref_pos) = upper.find("REFERENCES") {
                let ref_part = &item[ref_pos + "REFERENCES".len()..];
                if let Some((table_ref, after_ref)) = extract_identifier(ref_part.trim()) {
                    let cols_ref = extract_parenthesized_list(after_ref, "")
                        .unwrap_or_default();
                    let nom_contrainte = extract_nom_contrainte(item);
                    table.fks.push(FkSql {
                        cols,
                        table_ref,
                        cols_ref,
                        nom_contrainte,
                    });
                }
            }
        }
    } else if upper.contains("UNIQUE") {
        if let Some(cols) = extract_parenthesized_list(item, "UNIQUE") {
            table.uniques.push(cols);
        }
    }
}

/// Extrait une liste entre parenthèses après un mot-clé.
/// Trouve la parenthèse fermante CORRESPONDANT à la première ouvrante.
fn extract_parenthesized_list(s: &str, keyword: &str) -> Option<Vec<String>> {
    let upper = s.to_uppercase();
    let pos = if keyword.is_empty() {
        0
    } else {
        upper.find(keyword)? + keyword.len()
    };
    let rest = &s[pos..];
    let open = rest.find('(')?;
    // Trouve la parenthèse fermante correspondante (comptage de profondeur)
    let mut depth = 1;
    let mut close = None;
    for (i, c) in rest[open + 1..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + 1 + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close?;
    let inner = &rest[open + 1..close];
    Some(
        inner
            .split(',')
            .map(|c| c.trim().trim_matches('"').trim_matches('[').trim_matches(']').to_string())
            .filter(|c| !c.is_empty())
            .collect(),
    )
}
