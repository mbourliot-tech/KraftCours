//! « Créer une leçon » : compare la conception avant et après une étape faite à la main, et en tire
//! les commandes qui la refont et les gestes qui la montrent.

use crate::canal::Canal;
use crate::gestes::Geste;
use crate::lecon::{self, Commande};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Ce qu'on retient de la conception entre deux étapes.
#[derive(Default)]
pub struct Etat {
    /// Les étapes de `timeline.export_script`.
    pub script: Vec<Commande>,
    /// Nom de l'esquisse ouverte.
    pub ouverte: Option<String>,
    /// Libellés de l'historique d'annulation, du plus ancien au plus récent.
    pub outils: Vec<String>,
}

impl Etat {
    pub fn lire(canal: &mut Canal) -> Result<Self, String> {
        let script = canal.commande("timeline.export_script", json!({}))?;
        // En lot : seule, la commande est lue par la fenêtre, qui ne donne pas l'historique d'annulation.
        let lire = json!([{"command": "document.inspect", "params": {"bodies": "names", "history": true}}]);
        let etat = canal.requete("engine.batch", json!({"commands": lire}))?;
        Self::de(&script, &etat["results"][0])
    }

    pub fn de(script: &Value, etat: &Value) -> Result<Self, String> {
        let script: Vec<Commande> = serde_json::from_value(script["script"]["commands"].clone()).map_err(|e| e.to_string())?;
        script.iter().try_for_each(lecon::permise)?;
        if let Some(c) = script.iter().find(|c| !["timeline.add", "parameters.add"].contains(&c.command.as_str())) {
            return Err(format!("pas encore possible dans une leçon / not possible in a lesson yet: {}", c.command));
        }
        let ouverte = etat["sketches"].as_array().into_iter().flatten().find(|s| s["id"] == etat["active_sketch"]);
        let outils = etat["undo_history"].as_array().into_iter().flatten().rev().filter_map(|u| u["label"].as_str());
        Ok(Self { script, ouverte: ouverte.and_then(|s| s["name"].as_str()).map(String::from), outils: outils.map(String::from).collect() })
    }

    /// Dans l'ordre de création : une valeur peut dépendre d'un paramètre précédent.
    fn parametres(&self) -> Vec<(&str, &Commande)> {
        self.script.iter().filter(|c| c.command == "parameters.add").filter_map(|c| Some((c.params["name"].as_str()?, c))).collect()
    }

    fn fonctions(&self) -> Vec<&Commande> {
        self.script.iter().filter(|c| c.command == "timeline.add").collect()
    }

    /// Le contenu d'une esquisse, tel que le fichier le garde.
    fn esquisse(&self, nom: &str) -> Option<&Value> {
        self.script.iter().map(|c| &c.params).find(|p| p["feature"]["type"] == "sketch" && p["feature"]["name"] == nom)
    }
}

/// Les commandes qui font passer d'un état à l'autre. SolidCraft ne sait pas modifier une esquisse
/// d'un bloc : à partir de la première fonction changée, on enlève et on remet à l'identique.
pub fn commandes(avant: &Etat, apres: &Etat) -> Vec<Commande> {
    let nouvelle = |command: &str, params: Value| Commande { command: command.into(), params };
    let mut suite = Vec::new();
    let (p0, p1) = (avant.parametres(), apres.parametres());
    let trouver = |liste: &[(&str, &Commande)], nom: &str| liste.iter().find(|(n, _)| *n == nom).map(|(_, c)| c.params.clone());
    for (nom, c) in &p1 {
        match trouver(&p0, nom) {
            None => suite.push((*c).clone()),
            Some(a) if a != c.params => suite.push(nouvelle("parameters.change", json!({"name": nom, "expression": c.params["expression"]}))),
            _ => {}
        }
    }
    let (f0, f1) = (avant.fonctions(), apres.fonctions());
    let communes = f0.iter().zip(&f1).take_while(|(a, b)| a.params == b.params).count();
    let refaire = f0.len() > communes || f1.len() > communes;
    // L'esquisse ouverte est remplacée sans être terminée : SolidCraft jette une esquisse neuve
    // qu'on termine vide.
    let remplacee = f0[communes..].iter().any(|c| c.params["feature"]["name"].as_str() == avant.ouverte.as_deref());
    if avant.ouverte.is_some() && !remplacee && (refaire || avant.ouverte != apres.ouverte) {
        suite.push(nouvelle("sketch.finish", json!({})));
    }
    if f0.len() > communes {
        let ids: Vec<&Value> = f0[communes..].iter().map(|c| &c.params["feature"]["id"]).collect();
        suite.push(nouvelle("timeline.delete", json!({"features": ids})));
    }
    suite.extend(f1[communes..].iter().map(|c| (*c).clone()));
    suite.extend(p0.iter().filter(|(n, _)| trouver(&p1, n).is_none()).map(|(n, _)| nouvelle("parameters.delete", json!({"name": n}))));
    match &apres.ouverte {
        Some(nom) if refaire || avant.ouverte != apres.ouverte => suite.push(nouvelle("sketch.edit", json!({"sketch": nom}))),
        None if !suite.is_empty() => suite.push(nouvelle("view.home", json!({}))),
        _ => {}
    }
    suite
}

/// Les outils utilisés pendant l'étape, d'après l'historique d'annulation. `catalogue` donne les
/// commandes de chaque libellé.
pub fn outils(avant: &Etat, apres: &Etat, catalogue: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut ouverte = avant.ouverte.is_some();
    let mut suite: Vec<String> = Vec::new();
    for libelle in apres.outils.iter().skip(avant.outils.len()) {
        let ids = catalogue.get(libelle).map_or(&[][..], Vec::as_slice);
        let famille = |f: &str| ids.iter().find(|i| i.starts_with(f));
        let dans_l_ordre = if ouverte { ["sketch.", "solid."] } else { ["solid.", "sketch."] };
        let Some(id) = dans_l_ordre.iter().find_map(|f| famille(f)).or(ids.iter().find(|i| lecon::permise(&Commande { command: (*i).clone(), params: json!({}) }).is_ok())) else {
            continue;
        };
        if id.starts_with("solid.") && ouverte && suite.last().is_none_or(|d| d != "sketch.finish") {
            suite.push("sketch.finish".into());
        }
        ouverte = match id.as_str() {
            "sketch.create" | "sketch.edit" => true,
            "sketch.finish" => false,
            _ => ouverte && !id.starts_with("solid."),
        };
        suite.push(id.clone());
    }
    if ouverte && apres.ouverte.is_none() {
        suite.push("sketch.finish".into());
    }
    suite
}

/// Les gestes qui montrent ces outils. L'essentiel est montré, l'auteur peut compléter : le résultat
/// de l'étape vient des commandes.
pub fn gestes(avant: &Etat, apres: &Etat, outils: &[String]) -> Vec<Geste> {
    let neuves: Vec<&Commande> = apres.fonctions().into_iter().filter(|c| avant.fonctions().iter().all(|a| a.params["feature"]["id"] != c.params["feature"]["id"])).collect();
    let mut volumes = neuves.iter().map(|c| &c.params["feature"]).filter(|f| f["type"] != "sketch");
    let nom = neuves.iter().find(|c| c.params["feature"]["type"] == "sketch").and_then(|c| c.params["feature"]["name"].as_str()).or(avant.ouverte.as_deref());
    let mut dessin = nom.and_then(|n| Some(Dessin::de(avant.esquisse(n), apres.esquisse(n)?)));
    let mut suite = Vec::new();
    let mut precedent = "";
    for outil in outils {
        // Plusieurs traits, cercles ou cotes à la suite : le bouton n'est cliqué qu'une fois.
        let repete = precedent == outil && outil.starts_with("sketch.");
        precedent = outil;
        if !repete {
            match outil.strip_prefix("sketch.rectangle.") {
                Some(_) => suite.extend([Geste::Cliquer("family:Rectangle".into()), Geste::Cliquer(format!("dropdown:{outil}"))]),
                None if outil.starts_with("parameters.") => suite.push(Geste::Cliquer("toolbar:parameters.change".into())),
                None => suite.push(Geste::Cliquer(format!("toolbar:{outil}"))),
            }
        }
        match outil.as_str() {
            "sketch.create" => {
                let plan = nom.and_then(|n| apres.esquisse(n)).and_then(|e| e["feature"]["plane"]["name"].as_str());
                suite.extend(plan.filter(|p| ["XY", "XZ", "YZ"].contains(p)).map(|p| Geste::Plan(p.into())));
            }
            o if o.starts_with("sketch.") => suite.extend(dessin.as_mut().map(|d| d.gestes(o, repete)).unwrap_or_default()),
            "solid.extrude" => {
                if let Some(d) = volumes.next().and_then(|f| f["extent"]["distance"].as_str()) {
                    suite.extend([Geste::Taper(sans_mm(d)), Geste::Cliquer("dialog:ok".into())]);
                }
            }
            "solid.hole" => {
                let f = volumes.next();
                if let Some((p, d)) = f.and_then(|f| Some((serde_json::from_value::<[f64; 3]>(f["position"].clone()).ok()?, f["diameter"].as_str()?))) {
                    suite.extend([Geste::Point(p.map(arrondi)), Geste::Cliquer("dialog:Diameter".into()), Geste::Taper(sans_mm(d)), Geste::Cliquer("dialog:ok".into())]);
                }
            }
            "solid.revolve" => {
                if let Some(p) = volumes.next().and_then(|f| axe(apres, f)) {
                    suite.extend([Geste::Cliquer("dialog:Axis".into()), Geste::Point(p), Geste::Cliquer("dialog:ok".into())]);
                }
            }
            o if o.starts_with("solid.") => drop(volumes.next()),
            _ => {}
        }
    }
    suite
}

/// Le milieu du trait qui sert d'axe à une révolution, dans l'espace, si l'esquisse est sur un plan de l'origine.
fn axe(etat: &Etat, revolution: &Value) -> Option<[f64; 3]> {
    let esquisse = etat.script.iter().map(|c| &c.params).find(|p| p["feature"]["type"] == "sketch" && p["feature"]["id"] == revolution["sketch"])?;
    let i = esquisse["feature"]["sketch"]["curves"].as_array()?.iter().position(|c| c["id"] == revolution["axis"]["curve"])?;
    let courbes = Dessin::courbes(esquisse);
    let [x, y] = [0, 1].map(|k| arrondi((courbes[i].a[k] + courbes[i].b[k]) / 2.0));
    match esquisse["feature"]["plane"]["name"].as_str()? {
        "XY" => Some([x, y, 0.0]),
        "XZ" => Some([x, 0.0, -y]),
        "YZ" => Some([0.0, x, y]),
        _ => None,
    }
}

fn sans_mm(expression: &str) -> String {
    expression.strip_suffix(" mm").unwrap_or(expression).into()
}

/// Ce que l'étape a ajouté à une esquisse.
struct Dessin {
    courbes: Vec<Courbe>,
    /// Point où cliquer pour coter, point où poser la cote, valeur.
    cotes: std::vec::IntoIter<([f64; 2], [f64; 2], String)>,
    faites: usize,
    /// Où s'arrête le dernier trait montré.
    bout: Option<[f64; 2]>,
}

struct Courbe {
    genre: String,
    a: [f64; 2],
    b: [f64; 2],
    /// Les points de passage d'une spline.
    points: Vec<[f64; 2]>,
    rayon: f64,
}

impl Dessin {
    fn de(avant: Option<&Value>, apres: &Value) -> Self {
        let liste = |e: &Value, cle: &str| e["feature"]["sketch"][cle].as_array().cloned().unwrap_or_default();
        let connus = |cle: &str| -> Vec<Value> { avant.map(|a| liste(a, cle)).unwrap_or_default().iter().map(|x| x["id"].clone()).collect() };
        let toutes = Self::courbes(apres);
        // Les cotes se montrent sur le dessin tel qu'il était avant elles.
        let anciennes = avant.map(Self::courbes).unwrap_or_default();
        let (vieilles_courbes, vieilles_cotes) = (connus("curves"), connus("constraints"));
        let cotes = liste(apres, "constraints").into_iter().filter(|k| !vieilles_cotes.contains(&k["id"])).filter_map(|k| {
            let i = k["l"].as_u64().or(k["c"].as_u64())? as usize;
            let c = anciennes.get(i).or(toutes.get(i))?;
            let valeur = apres["params"].as_array()?.iter().find(|p| p["name"] == k["param"])?["expression"].as_str()?;
            let (vise, pose) = c.ou_coter(milieu(&toutes));
            Some((vise, pose, sans_mm(valeur)))
        });
        let cotes = cotes.collect::<Vec<_>>().into_iter();
        let neuves = liste(apres, "curves").iter().map(|c| !vieilles_courbes.contains(&c["id"])).collect::<Vec<_>>();
        Self { cotes, courbes: toutes.into_iter().zip(neuves).filter(|(_, n)| *n).map(|(c, _)| c).collect(), faites: 0, bout: None }
    }

    fn courbes(e: &Value) -> Vec<Courbe> {
        let s = &e["feature"]["sketch"];
        let point = |i: &Value| [0, 1].map(|k| i.as_u64().and_then(|i| s["points"][i as usize]["pos"][k].as_f64()).unwrap_or_default());
        let de = |c: &Value| {
            let genre = c["type"].as_str().unwrap_or_default().to_owned();
            let points: Vec<_> = c["pts"].as_array().into_iter().flatten().map(point).collect();
            let (a, b) = match (genre.as_str(), points.as_slice()) {
                ("circle", _) => (point(&c["c"]), point(&c["c"])),
                (_, [a, .., b]) => (*a, *b),
                _ => (point(&c["a"]), point(&c["b"])),
            };
            Courbe { genre, a, b, points, rayon: c["r"].as_f64().unwrap_or_default() }
        };
        s["curves"].as_array().into_iter().flatten().map(de).collect()
    }

    fn gestes(&mut self, outil: &str, repete: bool) -> Vec<Geste> {
        let reste = &self.courbes[self.faites.min(self.courbes.len())..];
        let rectangle = |n: usize| {
            let coins = reste.get(..n)?.iter().flat_map(|c| [c.a, c.b]);
            let (mut min, mut max) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
            for p in coins {
                min = [0, 1].map(|k| min[k].min(p[k]));
                max = [0, 1].map(|k| max[k].max(p[k]));
            }
            Some((min, max))
        };
        let (prises, points) = match outil {
            "sketch.rectangle.center" => (6, rectangle(6).map(|(a, b)| vec![[0, 1].map(|k| (a[k] + b[k]) / 2.0), a])),
            "sketch.rectangle.two_point" => (4, rectangle(4).map(|(a, b)| vec![a, b])),
            "sketch.circle.center" => (1, reste.first().map(|c| vec![c.a, [c.a[0] + c.rayon, c.a[1]]])),
            "sketch.line" => {
                let Some(c) = reste.first().filter(|c| c.genre == "line") else { return vec![] };
                let [a, b] = [c.a, c.b].map(|p| Geste::Esquisse(p.map(arrondi)));
                let suit = repete && self.bout.is_some_and(|p| (p[0] - c.a[0]).hypot(p[1] - c.a[1]) < 1e-3);
                self.bout = Some(c.b);
                self.faites += 1;
                return match (repete, suit) {
                    (_, true) => vec![b],
                    (false, _) => vec![a, b],
                    // Un trait détaché du précédent : on relâche l'outil, puis on le reprend.
                    _ => vec![Geste::Touche("Escape".into()), Geste::Cliquer("toolbar:sketch.line".into()), a, b],
                };
            }
            "sketch.spline.fit_point" => {
                let Some(c) = reste.first().filter(|c| c.genre == "spline") else { return vec![] };
                let points = c.points.iter().map(|p| Geste::Esquisse(p.map(arrondi)));
                let gestes = points.chain([Geste::Touche("Enter".into())]).collect();
                self.faites += 1;
                return gestes;
            }
            "sketch.dimension" => {
                let Some((vise, pose, valeur)) = self.cotes.next() else { return vec![] };
                return vec![Geste::Esquisse(vise), Geste::Esquisse(pose), Geste::Taper(valeur), Geste::Touche("Enter".into())];
            }
            _ => return vec![],
        };
        self.faites += prises;
        points.unwrap_or_default().into_iter().map(|p| Geste::Esquisse(p.map(arrondi))).collect()
    }
}

impl Courbe {
    /// Sur la courbe, loin des autres accroches (extrémités et milieu) ; puis à côté, vers l'extérieur.
    fn ou_coter(&self, centre: [f64; 2]) -> ([f64; 2], [f64; 2]) {
        const RECUL: f64 = 6.0;
        let vise = if self.genre == "circle" {
            [0, 1].map(|k| self.a[k] - self.rayon * std::f64::consts::FRAC_1_SQRT_2)
        } else {
            [0, 1].map(|k| self.a[k] + (self.b[k] - self.a[k]) * 0.375)
        };
        let d = [0, 1].map(|k| self.b[k] - self.a[k]);
        let normale = if self.genre == "circle" { [-1.0, -1.0] } else { [d[1], -d[0]] };
        let longueur = normale[0].hypot(normale[1]).max(1e-9);
        let vers_dehors = (0..2).map(|k| normale[k] * (vise[k] - centre[k])).sum::<f64>();
        let sens = if vers_dehors < 0.0 { -RECUL } else { RECUL };
        (vise.map(arrondi), [0, 1].map(|k| arrondi(vise[k] + normale[k] / longueur * sens)))
    }
}

fn milieu(courbes: &[Courbe]) -> [f64; 2] {
    let n = (courbes.len() * 2).max(1) as f64;
    [0, 1].map(|k| courbes.iter().map(|c| c.a[k] + c.b[k]).sum::<f64>() / n)
}

fn arrondi(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}
