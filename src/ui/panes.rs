//! ui/panes.rs — Volets latéraux : propriétés de l'objet sélectionné,
//! Panneaux MLD textuel et script LDD générés à partir du document.
//! Comme l'original (COutputWndMLD en bas, COutputWndSQL à droite — voir
//! analysis/sql-mld-report.md section (d)) : le MLD textuel est un panneau
//! docké en BAS de fenêtre, le script LDD une section du volet de droite.

use eframe::egui;
use crate::app::Etat;
use crate::domain::model::{Cardinalite, Cible, ContrainteHeritage, OperationRubrique, Rubrique, TypeRubrique};

/// Volet de droite : propriétés de la sélection (case « Propriétés ») puis
/// script LDD (case « Script LDD »), comme les panneaux de l'original.
pub fn dessine(ui: &mut egui::Ui, etat: &mut Etat) {
    // le volet défile : la liste des rubriques (avec leurs commentaires)
    // peut être plus haute que le panneau
    egui::ScrollArea::vertical().show(ui, |ui| {
        if etat.voir_section_proprietes {
            ui.heading("Propriétés");
            ui.separator();
            propriete_selection(ui, etat);
        }
        if etat.voir_section_ldd {
            if etat.voir_section_proprietes {
                ui.separator();
            }
            // Sélecteur de SGBD cible (groupe « SGBD cible » de l'original)
            let nom_sgbd = etat.doc.nom_sgbd();
            ui.horizontal(|ui| {
                ui.label("SGBD cible :");
                egui::ComboBox::from_id_source("sgbd_cible")
                    .selected_text(nom_sgbd)
                    .show_ui(ui, |ui| {
                        for s in crate::domain::model::SgbD::TOUS {
                            if ui.selectable_label(etat.doc.sgbd == *s, s.nom()).clicked()
                                && etat.doc.sgbd != *s
                            {
                                etat.doc.sgbd = *s;
                                etat.sale = true;
                            }
                        }
                    });
            });
            let (ldd, avertissements) = match crate::domain::iogen::try_script_ldd(&etat.doc) {
                Ok(script) => (script, Vec::new()),
                Err(warnings) => (String::new(), warnings),
            };
            if !avertissements.is_empty() {
                ui.group(|ui| {
                    ui.colored_label(egui::Color32::RED, "Génération LDD impossible :");
                    for avertissement in &avertissements {
                        ui.label(avertissement);
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.heading("LDD");
                if ui.add_enabled(avertissements.is_empty(), egui::Button::new("Copier")).clicked() {
                    ui.ctx().copy_text(ldd.clone());
                }
            });
            ui.separator();
            egui::ScrollArea::horizontal().max_height(420.0).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(ldd).monospace()).wrap(false));
            });
        }
    });
}

/// Panneau docké en bas : MLD textuel (case « MLD textuel » du ruban),
/// comme le panneau « MLD » de l'original.
pub fn dessine_mld(ui: &mut egui::Ui, etat: &mut Etat) {
    let mld = crate::domain::iogen::mld_textuel(&etat.doc);
    ui.horizontal(|ui| {
        ui.heading("MLD");
        if ui.button("Copier").clicked() {
            ui.ctx().copy_text(mld.clone());
        }
    });
    ui.separator();
    egui::ScrollArea::both().show(ui, |ui| {
        ui.add(egui::Label::new(egui::RichText::new(mld).monospace()).wrap(false));
    });
}

/// Éditeur de liste de rubriques : nom, type (modifiable à la volée), taille, clé, suppression.
/// Renvoie les opérations structurelles dans leur ordre d'application.
fn editeur_rubriques(ui: &mut egui::Ui, rubriques: &mut Vec<Rubrique>, suivant_id: &mut u32) -> Vec<OperationRubrique> {
    ui.label("Rubriques");
    let mut operations = Vec::new();
    let mut supprime: Option<usize> = None;
    for (i, rub) in rubriques.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut rub.nom).desired_width(90.0));
            // type modifiable à la volée
            egui::ComboBox::from_id_source(format!("type_rub_{}", rub.id))
                .selected_text(rub.type_r.libelle())
                .width(150.0)
                .show_ui(ui, |ui| {
                    for t in TypeRubrique::TOUS {
                        if ui.selectable_label(rub.type_r == *t, t.libelle()).clicked()
                            && rub.type_r != *t
                        {
                            rub.type_r = *t;
                            rub.invalider_sql_loo();
                            if rub.taille.is_none() {
                                rub.taille = t.taille_defaut();
                            }
                        }
                    }
                });
            // taille éditable quand le type en a une
            if rub.type_r.avec_taille() {
                let mut t = rub.taille.unwrap_or(1);
                ui.add(egui::DragValue::new(&mut t).clamp_range(1..=9999).speed(1.0));
                let nouvelle_taille = Some(t);
                if rub.taille != nouvelle_taille {
                    rub.taille = nouvelle_taille;
                    rub.invalider_sql_loo();
                }
            }
            if ui.button("✕").clicked() { supprime = Some(i); }
        });
        // propriétés (champs 1, 22, 23 de l'élément .loo, cartographiés sous
        // Wine) + commentaire (champ 47)
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.checkbox(&mut rub.identifiant, "🔑").on_hover_text("Identifiant (clé primaire)");
            ui.checkbox(&mut rub.not_null, "NN").on_hover_text("NOT NULL");
            ui.checkbox(&mut rub.unique, "UQ").on_hover_text("UNIQUE");
            ui.label("Comm. :");
            ui.add(egui::TextEdit::singleline(&mut rub.commentaire)
                .desired_width(110.0)
                .hint_text("commentaire"));
        });
        // nom logique / collation / complément (champs 10, 6, 11 — sondes Wine)
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.add(egui::TextEdit::singleline(&mut rub.nom_logique)
                .desired_width(75.0)
                .hint_text("nom logique"));
            let collation_edit = ui.add(egui::TextEdit::singleline(&mut rub.collation)
                .desired_width(60.0)
                .hint_text("collation"));
            if collation_edit.changed() {
                rub.invalider_sql_loo();
            }
            ui.add(egui::TextEdit::singleline(&mut rub.complement)
                .desired_width(75.0)
                .hint_text("complément"));
        });
    }
    if let Some(i) = supprime {
        rubriques.remove(i);
        operations.push(OperationRubrique::Suppression(i));
    }
    if ui.button("+ Rubrique").clicked() {
        let id_rub = *suivant_id;
        *suivant_id += 1;
        rubriques.push(Rubrique::nouveau(id_rub, "rubrique", TypeRubrique::TexteAsciiVariable, false));
        operations.push(OperationRubrique::Ajout);
    }
    operations
}

/// Sélecteur de cardinalité (0,1 / 1,1 / 0,n / 1,n) façon Looping.
fn editeur_cardinalite(ui: &mut egui::Ui, card: &mut Cardinalite, id: &str) {
    let mut choix = Cardinalite::TOUS.iter().position(|c| c == card).unwrap_or(0);
    egui::Grid::new(id).num_columns(4).show(ui, |ui| {
        for (k, c) in Cardinalite::TOUS.iter().enumerate() {
            if ui.selectable_label(choix == k, c.affiche()).clicked() { choix = k; }
        }
    });
    *card = Cardinalite::TOUS[choix];
}

/// Édite les propriétés de l'objet sélectionné (un seul à la fois).
fn propriete_selection(ui: &mut egui::Ui, etat: &mut Etat) {
    match etat.selection.unaire() {
        Some(Cible::Entite(id)) => {
            let doc = &mut etat.doc;
            let suivant_id = &mut doc.suivant_id;
            let mut operations = Vec::new();
            let mut noms_avant = Vec::new();
            if let Some(e) = doc.entites.iter_mut().find(|e| e.id == id) {
                ui.label(format!("Entité n°{}", e.id));
                ui.horizontal(|ui| {
                    ui.label("Nom :");
                    ui.text_edit_singleline(&mut e.nom);
                });
                ui.label("Commentaire :");
                ui.text_edit_multiline(&mut e.commentaire);
                ui.separator();
                noms_avant = e.rubriques.iter().map(|r| r.nom.clone()).collect();
                operations = editeur_rubriques(ui, &mut e.rubriques, suivant_id);
                if !operations.is_empty() {
                    e.invalider_hauteur_stockee();
                }
            } else {
                ui.label("Rien de sélectionné");
            }
            if !operations.is_empty() {
                doc.invalider_geometrie_participant(id);
                doc.propager_operations_rubriques_uml(Cible::Entite(id), &operations, &noms_avant);
            }
        }
        Some(Cible::Association(id)) => {
            let doc = &mut etat.doc;
            let suivant_id = &mut doc.suivant_id;
            let mut operations = Vec::new();
            let mut noms_avant = Vec::new();
            if let Some(a) = doc.associations.iter_mut().find(|a| a.id == id) {
                ui.label(format!("Association n°{}", a.id));
                ui.horizontal(|ui| {
                    ui.label("Nom :");
                    ui.text_edit_singleline(&mut a.nom);
                });
                ui.label("Commentaire :");
                ui.text_edit_multiline(&mut a.commentaire);
                ui.separator();
                noms_avant = a.rubriques.iter().map(|r| r.nom.clone()).collect();
                operations = editeur_rubriques(ui, &mut a.rubriques, suivant_id);
            } else {
                ui.label("Rien de sélectionné");
            }
            if !operations.is_empty() {
                doc.propager_operations_rubriques_uml(Cible::Association(id), &operations, &noms_avant);
            }
        }
        Some(Cible::Lien(id)) => {
            // Infos immuables d'abord (pour affichage)
            let (entite_id, assoc_id) = match etat.doc.liens.iter().find(|l| l.id == id) {
                Some(l) => (l.entite_id, l.association_id),
                None => return,
            };
            let (Some(e), Some(a)) = (etat.doc.entite(entite_id), etat.doc.association(assoc_id)) else {
                return;
            };
            let nom_e = e.nom.clone();
            let nom_a = a.nom.clone();

            if let Some(l) = etat.doc.liens.iter_mut().find(|l| l.id == id) {
                ui.label(format!("Lien n°{} — « {} » ↔ « {} »", l.id, nom_e, nom_a));
                ui.separator();

                // ----- Cardinalité (variantes A/B/C de la boîte « Lien » de l'original) -----
                ui.label("Cardinalité :");
                ui.horizontal(|ui| {
                    for c in Cardinalite::TOUS {
                        let selected = l.card_entite == *c && l.card_min.is_none();
                        if ui.selectable_label(selected, c.affiche()).clicked() {
                            l.card_entite = *c;
                            l.card_min = None;
                            l.card_max = None;
                            etat.sale = true;
                        }
                    }
                    // « Identifiant relatif » apparaît quand 1,1 est sélectionné (variante B)
                    if l.card_entite == Cardinalite::UnUn && l.card_min.is_none() {
                        if ui.checkbox(&mut l.identifiant_relatif, "Identifiant relatif").changed() {
                            etat.sale = true;
                        }
                    }
                });

                // Min/Max personnalisés (variante A : champs Min:/Max:)
                ui.horizontal(|ui| {
                    let mut use_custom = l.card_min.is_some() || l.card_max.is_some();
                    if ui.checkbox(&mut use_custom, "Min/Max personnalisés").changed() {
                        if use_custom {
                            l.card_min = Some(0);
                            l.card_max = Some(1);
                        } else {
                            l.card_min = None;
                            l.card_max = None;
                        }
                        etat.sale = true;
                    }
                    if use_custom {
                        ui.label("Min:");
                        let mut mn = l.card_min.unwrap_or(0);
                        if ui.add(egui::DragValue::new(&mut mn).clamp_range(0..=99).speed(1.0)).changed() {
                            l.card_min = Some(mn);
                            etat.sale = true;
                        }
                        ui.label("Max:");
                        let mut mx = l.card_max.unwrap_or(1);
                        if ui.add(egui::DragValue::new(&mut mx).clamp_range(1..=99).speed(1.0)).changed() {
                            l.card_max = Some(mx);
                            etat.sale = true;
                        }
                    }
                });

                ui.separator();

                // ----- Rôle (libellé + options, variantes A/C) -----
                ui.label("Rôle :");
                ui.horizontal(|ui| {
                    ui.label("Libellé :");
                    if ui.text_edit_singleline(&mut l.role_libelle).changed() {
                        etat.sale = true;
                    }
                });
                // « Afficher » + « Suffixer » + « Renommer » apparaissent quand le libellé est non vide (variante C)
                if !l.role_libelle.is_empty() {
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut l.role_afficher, "Afficher").changed() {
                            etat.sale = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut l.suffixer_cles, "Suffixer clés étrangères").changed() {
                            etat.sale = true;
                        }
                        if ui.checkbox(&mut l.renommer_cle, "Renommer clé étrangère").changed() {
                            etat.sale = true;
                        }
                    });
                }

                ui.separator();

                // ----- Lissage cassure (champ 55 de l'élément genre 1) -----
                // Visible seulement si le lien a des points de cassure.
                if !l.points.is_empty() {
                    if ui.checkbox(&mut l.lissage, "Lissage cassure").changed() {
                        etat.sale = true;
                    }
                }
            }
        }
        Some(Cible::Heritage(id)) => {
            // les infos lues immuablement d'abord, puis les modifications
            let Some(h) = etat.doc.heritages.iter().find(|h| h.id == id) else {
                ui.label("Rien de sélectionné");
                return;
            };
            let parent = etat.doc.entite(h.parent_id).map(|e| e.nom.clone()).unwrap_or_default();
            let noms: Vec<(usize, String)> = h.enfants.iter().enumerate()
                .map(|(i, &eid)| (i, etat.doc.entite(eid).map(|e| e.nom.clone()).unwrap_or_default()))
                .collect();
            // Noms des entités des liens d'héritage (pour éviter un double borrow)
            let noms_liens: Vec<(u32, String)> = h.liens_enfants.iter()
                .map(|lp| (lp.entite_id, etat.doc.entite(lp.entite_id).map(|e| e.nom.clone()).unwrap_or_default()))
                .collect();
            if let Some(h) = etat.doc.heritages.iter_mut().find(|h| h.id == id) {
                ui.label(format!("Héritage n°{}", h.id));
                ui.label(format!("Parent : {parent}"));
                ui.horizontal(|ui| {
                    ui.label("Nom :");
                    if ui.text_edit_singleline(&mut h.nom).changed() {
                        h.invalider_semantique_loo();
                    }
                });
                ui.label("Contrainte de participation :");
                for c in ContrainteHeritage::TOUS {
                    if ui.radio(h.contrainte == *c, c.nom()).clicked() && h.contrainte != *c {
                        h.contrainte = *c;
                        h.invalider_semantique_loo();
                    }
                }
                if ui.checkbox(&mut h.migration_rubriques,
                    "Migration des rubriques du surtype vers les sous-types").changed() {
                    h.invalider_semantique_loo();
                }
                ui.label("Commentaire :");
                if ui.text_edit_multiline(&mut h.commentaire).changed() {
                    h.invalider_semantique_loo();
                }
                ui.label("Script SQL associé à l'héritage :");
                if ui.text_edit_multiline(&mut h.script_sql).changed() {
                    h.invalider_semantique_loo();
                }
                ui.horizontal(|ui| {
                    ui.label("Position :");
                    if ui.add(egui::DragValue::new(&mut h.position).speed(1.0)).changed() {
                        h.invalider_semantique_loo();
                    }
                });
                ui.separator();
                ui.label("Enfants :");
                let mut supprime: Option<usize> = None;
                for (i, nom) in &noms {
                    ui.horizontal(|ui| {
                        ui.label(nom);
                        if ui.button("✕").clicked() { supprime = Some(*i); }
                    });
                }
                if let Some(i) = supprime {
                    h.enfants.remove(i);
                    h.invalider_semantique_loo();
                }

                // ----- Propriétés des liens d'héritage (dialogue « Lien » sur les arcs) -----
                // Éléments genre 3 du texte block[1] de chaque segment CDrawArcHeritage.
                // REA 2026-12-27 : scratchpad/rea-link-fields-findings.md §3.
                if !h.liens_enfants.is_empty() {
                    ui.separator();
                    ui.label("Liens d'héritage :");
                    let mut slot1_modifie = false;
                    for (idx, lp) in h.liens_enfants.iter_mut().enumerate() {
                        let nom_ent = noms_liens.get(idx)
                            .map(|(_, n)| n.clone()).unwrap_or_default();
                        ui.collapsing(format!("— {}", nom_ent), |ui| {
                            if ui.checkbox(&mut lp.surtype, "Surtype de l'héritage").changed() {
                                lp.invalider_element_loo();
                                slot1_modifie = true;
                                etat.sale = true;
                            }
                            if lp.surtype {
                                ui.horizontal(|ui| {
                                    ui.label("Expression critère :");
                                    if ui.text_edit_singleline(&mut lp.expression).changed() {
                                        lp.invalider_element_loo();
                                        slot1_modifie = true;
                                        etat.sale = true;
                                    }
                                });
                            }
                            if ui.checkbox(&mut lp.lissage, "Lissage cassure").changed() {
                                lp.invalider_element_loo();
                                slot1_modifie = true;
                                etat.sale = true;
                            }
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut lp.afficher, "Afficher").changed() {
                                    lp.invalider_element_loo();
                                    slot1_modifie = true;
                                    etat.sale = true;
                                }
                                if ui.checkbox(&mut lp.suffixer, "Suffixer clés étrangères").changed() {
                                    lp.invalider_element_loo();
                                    slot1_modifie = true;
                                    etat.sale = true;
                                }
                                if ui.checkbox(&mut lp.renommer, "Renommer clé étrangère").changed() {
                                    lp.invalider_element_loo();
                                    slot1_modifie = true;
                                    etat.sale = true;
                                }
                            });
                        });
                    }
                    if slot1_modifie {
                        h.invalider_semantique_loo();
                    }
                }
            }
        }
        Some(Cible::Illustration(id)) => {
            if let Some(crate::domain::model::Illustration::Texte { texte, .. }) = etat.doc
                .illustrations.iter_mut()
                .find(|i| i.id() == id)
            {
                ui.label("Texte libre");
                ui.text_edit_multiline(texte);
            } else if let Some(crate::domain::model::Illustration::Titre { texte, style, fond, .. }) = etat.doc
                .illustrations.iter_mut()
                .find(|i| i.id() == id)
            {
                ui.label("Titre (zone de texte)");
                ui.text_edit_multiline(texte);
                ui.separator();
                ui.label("Fond (base CDrawObj, sonde after_style) :");
                ui.horizontal(|ui| {
                    ui.label("Mode de couleur");
                    ui.add(egui::DragValue::new(&mut fond.mode).speed(1));
                });
                ui.horizontal(|ui| {
                    ui.label("Couleur de fond (COLORREF)");
                    ui.add(egui::DragValue::new(&mut fond.couleur).speed(1));
                });
                let cref = fond.couleur as u32;
                let cr = (cref & 0xFF) as u8;
                let cg = ((cref >> 8) & 0xFF) as u8;
                let cb = ((cref >> 16) & 0xFF) as u8;
                ui.horizontal(|ui| {
                    ui.label("Aperçu fond :");
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 16.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 2.0, egui::Color32::from_rgb(cr, cg, cb));
                    ui.label(format!("#{:02X}{:02X}{:02X}", cr, cg, cb));
                });
                ui.separator();
                ui.label("Formatage (style brut CDrawTitre) :");
                // Les 8×i32 terminaux restent exposés sans leur attribuer le
                // COLORREF de fond, qui appartient à la base CDrawObj.
                let labels = [
                    "Afficher contour", "Épaisseur contour", "Afficher fond", "Épaisseur ombre",
                    "Style brut [4] (incertain)", "Couleur ombre / Align H", "Align H / Align V", "Align V",
                ];
                for i in 0..8 {
                    ui.horizontal(|ui| {
                        ui.label(labels[i]);
                        ui.add(egui::DragValue::new(&mut style[i]).speed(1));
                    });
                }
            } else if let Some(crate::domain::model::Illustration::Image { chemin, .. }) = etat.doc
                .illustrations.iter_mut()
                .find(|i| i.id() == id)
            {
                ui.label("Image");
                ui.horizontal(|ui| {
                    ui.label("Chemin :");
                    ui.text_edit_singleline(chemin);
                });
                ui.label("L'original recharge l'image depuis ce chemin à l'ouverture.");
            } else if let Some(crate::domain::model::Illustration::Contrainte {
                rayon, type_contrainte, nom: nom_contrainte, commentaire, script_sql, liens, ..
            }) = etat.doc.illustrations.iter_mut().find(|i| i.id() == id)
            {
                ui.label("Contrainte");
                ui.horizontal(|ui| {
                    ui.label("Nom :");
                    ui.text_edit_singleline(nom_contrainte);
                });
                ui.label("Commentaire :");
                ui.text_edit_multiline(commentaire);
                ui.label("Script SQL associé à la contrainte :");
                ui.text_edit_multiline(script_sql);
                ui.separator();
                ui.label("Type :");
                let types = [
                    (0, "Exclusivité (X)"),
                    (1, "Totalité (T)"),
                    (2, "Partition (XT)"),
                    (3, "Simultanéité (S)"),
                    (4, "Inclusion (I)"),
                ];
                for (code, nom) in types {
                    let selected = *type_contrainte == code;
                    if ui.radio(selected, nom).clicked() {
                        *type_contrainte = code;
                        *rayon = crate::domain::model::rayon_type_contrainte(code);
                        etat.sale = true;
                    }
                }
                ui.separator();
                ui.label(format!("Liaisons : {} objet(s)", liens.len()));
                ui.label("Avec l'outil Contrainte actif, cliquez entités/associations pour lier/délier.");
            } else {
                ui.label("Illustration sélectionnée (Suppr pour supprimer)");
            }
        }
        None => {
            if etat.selection.vide() {
                ui.label("Rien de sélectionné");
                ui.label("Cliquez un objet de la feuille, ou créez-en un avec le ruban.");
            } else {
                ui.label(format!("{} objets sélectionnés", etat.selection.len()));
                ui.label("Maj+clic : ajouter/retirer un objet ; glisser dans le vide : sélection rectangulaire.");
                ui.label("Suppr : supprimer ; Ctrl+C/Ctrl+V : copier/coller ; boutons G/CX/D/H/CY/B : aligner.");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::propriete_selection;
    use crate::app::Etat;
    use crate::domain::model::{Cible, OperationRubrique, Rubrique, TypeRubrique, UmlLoo};
    use crate::infra::{loo, loo_write};
    use eframe::egui;

    #[derive(Debug, Clone, Copy)]
    enum Cote { Source, Boite }

    fn paire_uml() -> (Etat, u32, u32) {
        let mut etat = Etat::default();
        let parent = etat.doc.ajouter_association(300.0, 300.0);
        let boite = etat.doc.ajouter_entite(100.0, 100.0);
        {
            let e = etat.doc.entite_mut(boite).unwrap();
            e.rubriques.clear();
            e.uml_loo = Some(UmlLoo { parent: Some(parent), flags: 0, troisieme_csl1: vec![] });
            e.hauteur_stockee = Some(77);
        }
        for nom in ["a", "b"] {
            let id = etat.doc.next_id();
            etat.doc.association_mut(parent).unwrap().rubriques.push(
                Rubrique::nouveau(id, nom, TypeRubrique::TexteAsciiVariable, false));
            let id = etat.doc.next_id();
            etat.doc.entite_mut(boite).unwrap().rubriques.push(
                Rubrique::nouveau(id, nom, TypeRubrique::TexteAsciiVariable, false));
        }
        (etat, parent, boite)
    }

    fn paire_uml_avec_elements() -> (Etat, u32, u32) {
        let (mut etat, _, _) = paire_uml();
        let (octets, avertissements) = loo_write::serialize(&etat.doc);
        assert!(!avertissements.iter().any(|w| w.contains("boîte UML")), "{avertissements:?}");
        etat.doc = loo::parse(&octets).expect("re-parse de la paire UML").document;
        let parent = etat.doc.associations[0].id;
        let boite = etat.doc.entites.iter().find(|e| e.uml_loo.is_some()).unwrap().id;
        etat.doc.entite_mut(boite).unwrap().hauteur_stockee = Some(77);
        (etat, parent, boite)
    }

    fn noms(rubriques: &[Rubrique]) -> Vec<&str> {
        rubriques.iter().map(|r| r.nom.as_str()).collect()
    }

    fn dessine_proprietes(ctx: &egui::Context, etat: &mut Etat, evenements: Vec<egui::Event>)
        -> egui::FullOutput
    {
        let mut entree = egui::RawInput::default();
        entree.screen_rect = Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0), egui::vec2(1000.0, 1200.0)));
        entree.events = evenements;
        ctx.run(entree, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| propriete_selection(ui, etat));
        })
    }

    fn position_texte(sortie: &egui::FullOutput, texte: &str) -> egui::Pos2 {
        let mut positions: Vec<egui::Pos2> = sortie.shapes.iter().filter_map(|clippe| {
            match &clippe.shape {
                egui::Shape::Text(t) if t.galley.text() == texte => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            }
        }).collect();
        positions.sort_by(|a, b| a.y.total_cmp(&b.y).then_with(|| a.x.total_cmp(&b.x)));
        positions.first().copied().unwrap_or_else(|| panic!("bouton {texte:?} introuvable"))
    }

    fn clique(ctx: &egui::Context, etat: &mut Etat, texte: &str) {
        let sortie = dessine_proprietes(ctx, etat, vec![]);
        let pos = position_texte(&sortie, texte);
        dessine_proprietes(ctx, etat, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            dessine_proprietes(ctx, etat, vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            }]);
        }
    }

    fn verifie_edition(cote: Cote, suppression: bool) {
        let (mut etat, parent, boite) = paire_uml();
        etat.selection.definir(match cote {
            Cote::Source => Cible::Association(parent),
            Cote::Boite => Cible::Entite(boite),
        });
        let ctx = egui::Context::default();
        clique(&ctx, &mut etat, if suppression { "✕" } else { "+ Rubrique" });

        let attendu: &[&str] = if suppression { &["b"] } else { &["a", "b", "rubrique"] };
        let a = etat.doc.association(parent).unwrap();
        let e = etat.doc.entite(boite).unwrap();
        assert_eq!(noms(&a.rubriques), attendu.to_vec(), "relation après {cote:?}");
        assert_eq!(noms(&e.rubriques), attendu.to_vec(), "boîte après {cote:?}");
        assert_eq!(e.hauteur_stockee, None, "hauteur à recalculer après {cote:?}");
    }

    #[test]
    fn ajout_depuis_relation_synchronise_la_boite_uml() {
        verifie_edition(Cote::Source, false);
    }

    #[test]
    fn suppression_depuis_relation_synchronise_la_boite_uml() {
        verifie_edition(Cote::Source, true);
    }

    #[test]
    fn ajout_depuis_boite_uml_synchronise_la_relation() {
        verifie_edition(Cote::Boite, false);
    }

    #[test]
    fn suppression_depuis_boite_uml_synchronise_la_relation() {
        verifie_edition(Cote::Boite, true);
    }

    #[test]
    fn ajout_miroir_preserve_ids_et_elements_locaux() {
        for cote in [Cote::Source, Cote::Boite] {
            let (mut etat, parent, boite) = paire_uml_avec_elements();
            let avant_a = etat.doc.association(parent).unwrap().rubriques.clone();
            let avant_e = etat.doc.entite(boite).unwrap().rubriques.clone();
            assert!(avant_a.iter().any(|r| r.element_loo.is_some()));
            assert!(avant_e.iter().any(|r| r.element_loo.is_some()));
            etat.selection.definir(match cote {
                Cote::Source => Cible::Association(parent),
                Cote::Boite => Cible::Entite(boite),
            });
            let ctx = egui::Context::default();
            clique(&ctx, &mut etat, "+ Rubrique");

            let a = etat.doc.association(parent).unwrap();
            let e = etat.doc.entite(boite).unwrap();
            for (avant, apres) in [(&avant_a, &a.rubriques), (&avant_e, &e.rubriques)] {
                for ancien in avant {
                    let nouveau = apres.iter().find(|r| r.nom == ancien.nom).unwrap();
                    assert_eq!(nouveau.id, ancien.id, "id local après {cote:?}");
                    assert_eq!(nouveau.element_loo.as_deref(), ancien.element_loo.as_deref(),
                        "élément local après {cote:?}");
                }
            }
            let nouvelle_a = a.rubriques.last().unwrap();
            let nouvelle_e = e.rubriques.last().unwrap();
            assert_eq!(nouvelle_a.nom.as_str(), "rubrique");
            assert_eq!(nouvelle_e.nom.as_str(), "rubrique");
            assert_ne!(nouvelle_a.id, nouvelle_e.id, "ids distincts après {cote:?}");
            assert!(nouvelle_a.element_loo.is_none());
            assert!(nouvelle_e.element_loo.is_none(), "aucun élément brut cloné après {cote:?}");

            let nom_parent = a.nom.clone();
            let nom_boite = e.nom.clone();
            let (octets, avertissements) = loo_write::serialize(&etat.doc);
            assert!(!avertissements.iter().any(|w| w.contains("boîte UML")), "{avertissements:?}");
            let relu = loo::parse(&octets).expect("re-parse après ajout miroir").document;
            let parent_relu = relu.associations.iter()
                .find(|association| association.nom == nom_parent).unwrap().id;
            let boite_relue = relu.entites.iter().find(|entite| {
                entite.nom == nom_boite
                    && entite.uml_loo.as_ref().and_then(|uml| uml.parent) == Some(parent_relu)
            }).unwrap();
            assert_eq!(noms(&relu.association(parent_relu).unwrap().rubriques),
                vec!["a", "b", "rubrique"], "relation relue après {cote:?}");
            assert_eq!(noms(&boite_relue.rubriques), vec!["a", "b", "rubrique"],
                "boîte relue après {cote:?}");
            assert!(boite_relue.hauteur_stockee.is_some(),
                "hauteur sérialisée après {cote:?}");
        }
    }

    #[test]
    fn propagation_ne_modifie_pas_les_noms_divergents() {
        let noms_avant = vec!["a".to_string(), "b".to_string()];

        let (mut etat, parent, boite) = paire_uml();
        etat.doc.entite_mut(boite).unwrap().rubriques[0].nom = "autre".into();
        let avant = etat.doc.entite(boite).unwrap().rubriques.clone();
        let id = etat.doc.next_id();
        etat.doc.association_mut(parent).unwrap().rubriques.push(
            Rubrique::nouveau(id, "rubrique", TypeRubrique::TexteAsciiVariable, false));
        etat.doc.propager_operations_rubriques_uml(
            Cible::Association(parent), &[OperationRubrique::Ajout], &noms_avant);
        assert_eq!(etat.doc.entite(boite).unwrap().rubriques, avant);
        assert_eq!(etat.doc.entite(boite).unwrap().hauteur_stockee, Some(77));

        let (mut etat, parent, boite) = paire_uml();
        etat.doc.association_mut(parent).unwrap().rubriques[0].nom = "autre".into();
        let avant = etat.doc.association(parent).unwrap().rubriques.clone();
        let id = etat.doc.next_id();
        etat.doc.entite_mut(boite).unwrap().rubriques.push(
            Rubrique::nouveau(id, "rubrique", TypeRubrique::TexteAsciiVariable, false));
        etat.doc.propager_operations_rubriques_uml(
            Cible::Entite(boite), &[OperationRubrique::Ajout], &noms_avant);
        assert_eq!(etat.doc.association(parent).unwrap().rubriques, avant);
    }

    #[test]
    fn affichage_des_proprietes_ne_modifie_pas_le_document() {
        let mut etat = Etat::default();
        let entite = etat.doc.ajouter_entite(100.0, 100.0);
        let association = etat.doc.ajouter_association(300.0, 300.0);

        for cible in [Cible::Entite(entite), Cible::Association(association)] {
            etat.selection.effacer();
            etat.selection.ajouter(cible);
            let avant = etat.doc.clone();
            for _ in 0..3 {
                eframe::egui::__run_test_ui(|ui| propriete_selection(ui, &mut etat));
            }
            assert_eq!(etat.doc, avant, "affichage de {cible:?}");
        }
    }
}
