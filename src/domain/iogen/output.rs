//! Formats de sortie : script LDD SQL, MLD textuel et MLD XML.
//! Extrait de domain/iogen.rs le 2026-12-27 (refactoring SOLID).

use super::derive::{deriver, deriver_with_warnings, Table};
use super::sql::{parametres_custom_fresh, pousse_avertissement};
use super::topo::tri_topologique;
use crate::domain::model::{Document, SgbD};

/// Le script LDD complet (CREATE TABLE ...), mise en page proche de l'original :
/// parenthèse sur la même ligne, CRLF, contraintes PK puis AK puis FK (Wine).
pub fn script_ldd(doc: &Document) -> String {
    script_ldd_with_warnings(doc).0
}

/// Génère le script et conserve les diagnostics custom. Les appelants de
/// production doivent utiliser `try_script_ldd` pour ne jamais exporter le
/// fallback marqué lorsqu'un avertissement est présent.
pub fn script_ldd_with_warnings(doc: &Document) -> (String, Vec<String>) {
    let mut warnings = Vec::new();
    if doc.sgbd == SgbD::Custom && parametres_custom_fresh(doc).is_none() {
        pousse_avertissement(
            &mut warnings,
            "SGBD personnalisé : paramètres absents ou obsolètes ; export LDD bloqué".to_string(),
        );
    }
    if doc.sgbd == SgbD::Generique {
        if let Some(mode) = doc.mode_sgbd_brut() {
            if SgbD::depuis_mode(mode).is_none() {
                pousse_avertissement(
                    &mut warnings,
                    format!("mode SGBD original inconnu ({mode}) : export LDD bloqué"),
                );
            }
        }
    }
    let tables = tri_topologique(deriver_with_warnings(doc, &mut warnings));
    (rendre_script_ldd(&tables), warnings)
}

/// API fail-closed utilisée par le panneau et l'export : aucune chaîne SQL
/// n'est retournée si l'état custom est incomplet ou obsolète.
pub fn try_script_ldd(doc: &Document) -> Result<String, Vec<String>> {
    let (script, warnings) = script_ldd_with_warnings(doc);
    if warnings.is_empty() { Ok(script) } else { Err(warnings) }
}

fn rendre_script_ldd(tables: &[Table]) -> String {
    let mut out = String::new();
    for t in tables {
        out.push_str(&format!("CREATE TABLE {} (\r\n", t.nom));
        let mut items: Vec<String> = Vec::new();
        for c in &t.cols {
            let mut ligne = format!("    {} {}", c.nom, c.sql);
            if !c.nullable {
                ligne.push_str(" NOT NULL");
            }
            items.push(ligne);
        }
        if !t.pk.is_empty() {
            items.push(format!(
                "    CONSTRAINT {}_PK PRIMARY KEY ({})",
                t.court,
                t.pk.join(", ")
            ));
        }
        for ak in &t.aks {
            items.push(format!(
                "    CONSTRAINT {} UNIQUE ({})",
                ak.nom,
                ak.cols.join(", ")
            ));
        }
        // case « UNIQUE » d'une rubrique (champ 23 de l'élément .loo) :
        // contrainte au même style que les AK de migration.
        for c in &t.cols {
            if c.unique {
                items.push(format!(
                    "    CONSTRAINT {}_{}_AK UNIQUE ({})",
                    t.court, c.nom, c.nom
                ));
            }
        }
        for fk in &t.fks {
            items.push(format!(
                "    CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {} ({})",
                fk.nom,
                fk.cols.join(", "),
                fk.table_ref,
                fk.cols_ref.join(", ")
            ));
        }
        out.push_str(&items.join(",\r\n"));
        out.push_str("\r\n);\r\n\r\n");
    }
    out
}

/// Le MLD textuel : une ligne par table, colonnes FK préfixées de '#'.
pub fn mld_textuel(doc: &Document) -> String {
    let tables = tri_topologique(deriver(doc));
    let mut out = String::new();
    for t in &tables {
        let cols: Vec<String> = t
            .cols
            .iter()
            .map(|c| {
                if c.etrangere {
                    format!("#{}", c.nom)
                } else {
                    c.nom.clone()
                }
            })
            .collect();
        out.push_str(&format!("{} ({})\n", t.nom, cols.join(", ")));
    }
    out
}

/// Exporte le MLD textuel au format XML (ruban : « MLD textuel au format XML... »).
/// Structure : <mld><table nom="..."><colonne nom="..." pk="..." fk="..."/></table>...</mld>
pub fn mld_xml(doc: &Document) -> String {
    let tables = tri_topologique(deriver(doc));
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<mld>\n");
    for t in &tables {
        let pk_set: std::collections::HashSet<&str> = t.pk.iter().map(|s| s.as_str()).collect();
        out.push_str(&format!("  <table nom=\"{}\">\n", xml_escape(&t.nom)));
        for c in &t.cols {
            let pk = if pk_set.contains(c.nom.as_str()) {
                "1"
            } else {
                "0"
            };
            let fk = if c.etrangere { "1" } else { "0" };
            out.push_str(&format!(
                "    <colonne nom=\"{}\" pk=\"{}\" fk=\"{}\"/>\n",
                xml_escape(&c.nom),
                pk,
                fk
            ));
        }
        for fk in &t.fks {
            out.push_str(&format!(
                "    <cle_etrangere table=\"{}\"/>\n",
                xml_escape(&fk.table_ref)
            ));
        }
        out.push_str("  </table>\n");
    }
    out.push_str("</mld>\n");
    out
}

/// Échappe les caractères spéciaux XML dans une chaîne.
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
