//! main.rs — Point d'entrée : lance l'application eframe.

use eframe::egui;

mod app;
mod build_version;
mod domain;
mod infra;
mod ui;

fn main() -> Result<(), eframe::Error> {
    // Mode test du parseur : tuxloop --parse fichier.loo
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && args[1] == "--version" {
        println!("{}", crate::build_version::VERSION);
        return Ok(());
    }
    if args.len() > 3 && args[1] == "--convert" {
        // tuxloop --convert entree.loo sortie.loo : réécrit un .loo (test du sérialiseur)
        match std::fs::read(&args[2]) {
            Ok(donnees) => match crate::infra::loo::parse(&donnees) {
                Ok(resultat) => {
                    for a in &resultat.avertissements { eprintln!("avertissement lecture : {a}"); }
                    let (octets, avertissements) = crate::infra::loo_write::serialize(&resultat.document);
                    for a in &avertissements { eprintln!("avertissement écriture : {a}"); }
                    match std::fs::write(&args[3], &octets) {
                        Ok(()) => {
                            println!("écrit : {} ({} octets)", args[3], octets.len());
                            std::process::exit(0);
                        }
                        Err(e) => { eprintln!("écriture impossible : {e}"); std::process::exit(1); }
                    }
                }
                Err(e) => { eprintln!("erreur de parse : {e}"); std::process::exit(1); }
            },
            Err(e) => { eprintln!("lecture impossible : {e}"); std::process::exit(1); }
        }
    }
    if args.len() > 2 && args[1] == "--parse" {
        match std::fs::read(&args[2]) {
            Ok(donnees) => match crate::infra::loo::parse(&donnees) {
                Ok(resultat) => {
                    println!("entités : {}", resultat.document.entites.len());
                    println!("mode MCD : {} (0=Standard, 1=Flèche DF, 2=Asso simplifiée)", resultat.document.mode_mcd);
                    println!("mode UML : {} (0=Standard, 1=Simplifié)", resultat.document.mode_uml);
                    for e in &resultat.document.entites {
                        println!("  [{}] {} ({} rubriques) @({:.0},{:.0})", e.id, e.nom, e.rubriques.len(), e.x, e.y);
                    }
                    println!("associations : {}", resultat.document.associations.len());
                    for a in &resultat.document.associations {
                        println!("  [{}] {} @({:.0},{:.0}) marge={} flag={}", a.id, a.nom, a.x, a.y, a.marge, a.flag_rendu);
                    }
                    println!("liens : {}", resultat.document.liens.len());
                    for l in &resultat.document.liens {
                        let en = resultat.document.entite(l.entite_id).map(|e| e.nom.as_str()).unwrap_or("?");
                        let an = resultat.document.association(l.association_id).map(|a| a.nom.as_str()).unwrap_or("?");
                        let pts = if l.points.is_empty() { String::new() } else {
                            format!(" points={:?}", l.points)
                        };
                        let mut extras = Vec::new();
                        if let (Some(mn), Some(mx)) = (l.card_min, l.card_max) {
                            extras.push(format!("min={} max={}", mn, mx));
                        }
                        if l.identifiant_relatif { extras.push("ident_rel".into()); }
                        if !l.role_libelle.is_empty() {
                            extras.push(format!("role=\"{}\"{}", l.role_libelle, if l.role_afficher { " (affiché)" } else { "" }));
                        }
                        if l.suffixer_cles { extras.push("suffixer".into()); }
                        if l.renommer_cle { extras.push("renommer".into()); }
                        if l.lissage { extras.push("lissage".into()); }
                        let ext = if extras.is_empty() { String::new() } else { format!(" [{}]", extras.join(", ")) };
                        println!("  [{}] {} — {} : entité {} / asso {}{}{}", l.id, en, an, l.card_entite.affiche(), l.card_asso.affiche(), pts, ext);
                    }
                    for e in &resultat.document.entites {
                        let rubs: Vec<String> = e.rubriques.iter()
                            .map(|r| format!("{}:{}{}", r.nom, r.type_r.affiche_court(r.taille), if r.identifiant { " 🔑" } else { "" }))
                            .collect();
                        println!("  rubriques de {} : {}", e.nom, rubs.join(", "));
                    }
                    println!("héritages : {}", resultat.document.heritages.len());
                    for h in &resultat.document.heritages {
                        let pn = resultat.document.entite(h.parent_id).map(|e| e.nom.as_str()).unwrap_or("?");
                        let enf: Vec<&str> = h.enfants.iter().filter_map(|&c| resultat.document.entite(c).map(|e| e.nom.as_str())).collect();
                        println!("  [{}] parent={} enfants={:?} contrainte={}", h.id, pn, enf, h.contrainte.affiche());
                        for lp in &h.liens_enfants {
                            let en = resultat.document.entite(lp.entite_id).map(|e| e.nom.as_str()).unwrap_or("?");
                            let mut extras = Vec::new();
                            if lp.surtype { extras.push("surtype".into()); }
                            if !lp.expression.is_empty() { extras.push(format!("expr=\"{}\"", lp.expression)); }
                            if lp.lissage { extras.push("lissage".into()); }
                            if lp.afficher { extras.push("afficher".into()); }
                            if lp.suffixer { extras.push("suffixer".into()); }
                            if lp.renommer { extras.push("renommer".into()); }
                            if !extras.is_empty() {
                                println!("      lien {} : [{}]", en, extras.join(", "));
                            }
                        }
                    }
                    println!("avertissements : {}", resultat.avertissements.len());
                    for a in &resultat.avertissements { println!("  ! {a}"); }
                    std::process::exit(0);
                }
                Err(e) => { eprintln!("erreur de parse : {e}"); std::process::exit(1); }
            },
            Err(e) => { eprintln!("lecture impossible : {e}"); std::process::exit(1); }
        }
    }

    // taille de fenêtre : 1500×900 par défaut, surchargeable par
    // TUXLOOP_TAILLE=LargeurxHauteur (utile pour les captures de test)
    let taille = std::env::var("TUXLOOP_TAILLE").ok()
        .and_then(|v| {
            let (l, h) = v.split_once('x')?;
            Some((l.parse::<f32>().ok()?, h.parse::<f32>().ok()?))
        })
        .unwrap_or((1500.0, 900.0));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([taille.0, taille.1])
            .with_title(format!("Tuxloop — MCD {}", crate::build_version::VERSION)),
        ..Default::default()
    };
    // un .loo passé en argument s'ouvre au démarrage (tuxloop fichier.loo)
    let chemin_initial = args.iter().skip(1)
        .find(|a| !a.starts_with('-'))
        .map(std::path::PathBuf::from);
    eframe::run_native(
        "Tuxloop",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(if std::env::var("TUXLOOP_DARK").is_ok() {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
            let mut app = app::TuxloopApp::default();
            if let Some(chemin) = &chemin_initial {
                match std::fs::read(chemin) {
                    Ok(donnees) => match crate::infra::loo::parse(&donnees) {
                        Ok(res) => {
                            // Détecter un document vide avec avertissements
                            let vide = res.document.entites.is_empty()
                                && res.document.associations.is_empty()
                                && res.document.liens.is_empty()
                                && res.document.illustrations.is_empty();
                            if vide && !res.avertissements.is_empty() {
                                app.erreur_ouverture = Some(format!(
                                    "Fichier lu mais aucun objet décodé.\n\nAvertissements :\n{}",
                                    res.avertissements.join("\n")
                                ));
                            } else {
                                for a in &res.avertissements { eprintln!("avertissement : {a}"); }
                                app.etat.doc = res.document;
                                app.etat.chemin = Some(chemin.clone());
                                app.reinitialiser_apres_ouverture();
                                app.ajuster_au_demarrage = true;
                            }
                        }
                        Err(e) => {
                            eprintln!("erreur d'ouverture : {e}");
                            app.erreur_ouverture = Some(format!("{e}"));
                        }
                    },
                    Err(e) => {
                        eprintln!("lecture impossible : {e}");
                        app.erreur_ouverture = Some(format!("lecture impossible : {e}"));
                    }
                }
            }
            Box::new(app)
        }),
    )
}
