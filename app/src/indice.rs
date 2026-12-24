//! L'indice de l'exercice : la première étape de la démonstration que l'élève n'a pas encore faite,
//! ou celle à revoir d'après la première erreur trouvée.

use crate::controles::Faute;
use crate::lecon::{Etape, Lecon};
use serde_json::Value;

/// Ce qu'une commande ajoute à la conception : le début du `type` de la fonction dans l'historique.
fn genre(commande: &str) -> Option<&'static str> {
    if commande == "sketch.create" {
        return Some("Sketch");
    }
    let outil = commande.strip_prefix("solid.")?.split('.').next()?;
    ["Extrude", "Hole", "Fillet", "Chamfer", "Shell", "Revolve", "Mirror", "Pattern"].into_iter().find(|g| g.eq_ignore_ascii_case(outil))
}

/// Les outils d'une étape. Une leçon créée dans l'appli remet des fonctions enregistrées
/// (`timeline.add`) : on retrouve l'outil que l'élève doit prendre. `vues` : les fonctions déjà faites.
fn outils(e: &Etape, vues: &mut Vec<Value>) -> Vec<String> {
    let rouverte = e.commandes.iter().any(|c| c.command == "sketch.edit");
    let mut outils = Vec::new();
    for c in &e.commandes {
        let f = &c.params["feature"];
        match c.command.as_str() {
            "timeline.add" if f["type"] == "sketch" => {
                let nouvelle = !vues.contains(&f["id"]);
                outils.extend(nouvelle.then(|| "sketch.create".to_owned()));
                outils.extend(f["sketch"]["curves"].as_array().filter(|c| !c.is_empty()).map(|_| "sketch.draw".to_owned()));
                outils.extend(c.params["params"].as_array().map(|_| "sketch.dimension".to_owned()));
            }
            "timeline.add" if vues.contains(&f["id"]) => {}
            "timeline.add" => outils.push(format!("solid.{}", f["type"].as_str().unwrap_or_default())),
            "sketch.edit" => {}
            autre => outils.push(autre.into()),
        }
        if c.command == "timeline.add" {
            vues.push(f["id"].clone());
        }
    }
    let esquisse = e.commandes.iter().any(|c| c.command == "timeline.add" && c.params["feature"]["type"] == "sketch");
    if esquisse && !rouverte {
        outils.push("sketch.finish".into());
    }
    outils
}

/// L'étape à remontrer ; `None` si tout est juste. `etat` est la réponse de `document.inspect`,
/// `esquisse` celle de `sketch.inspect` si une esquisse est ouverte.
pub fn etape(lecon: &Lecon, etat: &Value, esquisse: Option<&Value>, fautes: &[Faute]) -> Option<usize> {
    let mut vues = Vec::new();
    let outils: Vec<Vec<String>> = lecon.etapes.iter().map(|e| outils(e, &mut vues)).collect();
    let commandes: Vec<(usize, &str)> = outils.iter().enumerate().flat_map(|(n, o)| o.iter().map(move |c| (n, c.as_str()))).collect();
    let premiere = |f: &dyn Fn(&str) -> bool| commandes.iter().find(|(_, c)| f(c)).map(|(n, _)| *n);
    let derniere = |f: &dyn Fn(&str) -> bool| commandes.iter().rev().find(|(_, c)| f(c)).map(|(n, _)| *n);
    let liste = |cle: &str| etat[cle].as_array().map_or(&[][..], Vec::as_slice);

    if let Some(ouverte) = esquisse {
        // L'esquisse ouverte est la dernière commencée : on cherche dans la même de la leçon.
        let rang = liste("sketches").len().max(1) - 1;
        let debut = commandes.iter().enumerate().filter(|(_, (_, c))| *c == "sketch.create").map(|(i, _)| i).nth(rang).unwrap_or(0);
        let suite = commandes[debut..].iter().skip(1);
        // Sans les arêtes que SolidCraft projette tout seul depuis la face.
        let courbes = ouverte["curves"].as_array().into_iter().flatten().filter(|c| c["link"].is_null()).count();
        let libre = ouverte["dof"].as_i64().unwrap_or(0);
        let voulu = |c: &str| match (courbes, libre) {
            (0, _) => c.starts_with("sketch.") && c != "sketch.dimension",
            (_, 1..) => c == "sketch.dimension",
            _ => c == "sketch.finish",
        };
        return suite.clone().find(|(_, c)| voulu(c)).or(suite.clone().find(|(_, c)| *c == "sketch.finish")).map(|(n, _)| *n);
    }

    if liste("params").iter().all(|p| p["model"] == true) && let Some(n) = premiere(&|c| c.starts_with("parameters.")) {
        return Some(n);
    }
    let mut faits: Vec<&str> = liste("timeline").iter().filter_map(|f| f["type"].as_str()).collect();
    for (n, c) in &commandes {
        let Some(g) = genre(c) else { continue };
        match faits.iter().position(|t| t.contains(g)) {
            Some(i) => drop(faits.swap_remove(i)),
            None => return Some(*n),
        }
    }

    let cote = |c: &str| c == "sketch.dimension";
    let percer = |c: &str| c == "solid.hole";
    let repeter = |c: &str| c.starts_with("solid.pattern") || c == "solid.mirror";
    let volume = |c: &str| c.starts_with("solid.");
    match fautes.first()?.code {
        "aucun-trou" | "diametre" | "non-traversant" | "decentre" => premiere(&percer).or(premiere(&cote)),
        "nombre-de-trous" | "ecart-des-trous" => derniere(&repeter).or(premiere(&percer)),
        "dimensions" | "esquisse-libre" => premiere(&cote),
        "parametre" => premiere(&|c| c.starts_with("parameters.")),
        _ => derniere(&volume),
    }
}
