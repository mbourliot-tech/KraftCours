//! Vérifie l'exercice de l'élève par des mesures, sans IA et sans rien modifier.

use crate::lecon::Controle;
use serde::Serialize;
use serde_json::{Value, json};

const TOLERANCE: f64 = 0.01;

/// Une erreur de l'élève : `code` choisit la phrase dans `lecons/langues/`, `valeurs` la complète.
#[derive(Debug, Serialize)]
pub struct Faute {
    pub code: &'static str,
    pub valeurs: Value,
}

fn faute(code: &'static str, valeurs: Value) -> Faute {
    Faute { code, valeurs }
}

/// `lancer` exécute une commande de lecture de SolidCraft.
pub fn verifier(controles: &[Controle], mut lancer: impl FnMut(&str, Value) -> Result<Value, String>) -> Result<Vec<Faute>, String> {
    let conception = lancer("document.inspect", json!({"bodies": "names"}))?;
    if !conception["active_sketch"].is_null() {
        return Ok(vec![faute("esquisse-ouverte", json!({}))]);
    }
    if let Some(f) = liste(&conception, "timeline").iter().find(|f| !f["error"].is_null()) {
        return Ok(vec![faute("fonction-en-erreur", json!({"nom": f["name"]}))]);
    }
    let mesures = lancer("inspect.measure", json!({}))?;
    let corps = liste(&mesures, "bodies");
    if corps.is_empty() {
        return Ok(vec![faute("aucun-corps", json!({}))]);
    }
    let encombrement = Encombrement::de(corps);
    let mut fautes = Vec::new();
    for c in controles {
        match c {
            Controle::Corps { nombre } if corps.len() != *nombre => {
                // Les autres mesures n'auraient pas de sens.
                return Ok(vec![faute("nombre-de-corps", json!({"trouve": corps.len(), "attendu": nombre}))]);
            }
            Controle::Corps { .. } => {}
            Controle::Dimensions { valeurs } => {
                let trouve = triees(encombrement.tailles());
                let attendu = triees(*valeurs);
                if trouve.iter().zip(attendu).any(|(t, a)| (t - a).abs() > TOLERANCE) {
                    fautes.push(faute("dimensions", json!({"trouve": ecrire(trouve), "attendu": ecrire(attendu)})));
                }
            }
            Controle::Trous { nombre, diametre, traversant, centre } => {
                let reponse = lancer("inspect.holes", json!({}))?;
                let trous = liste(&reponse, "holes");
                if trous.is_empty() && *nombre > 0 {
                    fautes.push(faute("aucun-trou", json!({})));
                    continue;
                }
                if trous.len() != *nombre {
                    fautes.push(faute("nombre-de-trous", json!({"trouve": trous.len(), "attendu": nombre})));
                    continue;
                }
                for t in trous {
                    let d = t["diameter"].as_f64().unwrap_or_default();
                    if (d - diametre).abs() > TOLERANCE {
                        fautes.push(faute("diametre", json!({"trouve": nombre_court(d), "attendu": nombre_court(*diametre)})));
                    }
                    if *traversant && t["through"] != true {
                        fautes.push(faute("non-traversant", json!({})));
                    }
                    let ecart = distance_a_l_axe(encombrement.milieu(), point(&t["center"]), point(&t["axis"]));
                    if *centre && ecart > TOLERANCE {
                        fautes.push(faute("decentre", json!({"trouve": nombre_court(ecart)})));
                    }
                }
            }
            Controle::EcartDesTrous { valeur } => {
                let reponse = lancer("inspect.holes", json!({}))?;
                let trous = liste(&reponse, "holes");
                let ecart = trous.iter().flat_map(|a| trous.iter().map(move |b| (a, b)));
                let ecart = ecart.map(|(a, b)| distance_a_l_axe(point(&a["center"]), point(&b["center"]), point(&b["axis"]))).fold(0.0, f64::max);
                if fautes.is_empty() && (ecart - valeur).abs() > TOLERANCE {
                    fautes.push(faute("ecart-des-trous", json!({"trouve": nombre_court(ecart), "attendu": nombre_court(*valeur)})));
                }
            }
            Controle::Parametres { noms } => {
                let reponse = lancer("parameters.list", json!({"filter": "user"}))?;
                let utilise = |n: &String| liste(&reponse, "parameters").iter().any(|p| p["name"] == **n && !liste(p, "used_by").is_empty());
                fautes.extend(noms.iter().filter(|n| !utilise(n)).map(|n| faute("parametre", json!({"nom": n}))));
            }
            Controle::Volume { valeur } => {
                let volume = mesures["total"]["volume_mm3"].as_f64().unwrap_or_default();
                if fautes.is_empty() && (volume - valeur).abs() > valeur * 1e-4 {
                    fautes.push(faute("forme", json!({})));
                }
            }
            Controle::EsquissesContraintes {} => {
                let esquisses = liste(&conception, "sketches");
                if esquisses.is_empty() {
                    fautes.push(faute("sans-esquisse", json!({})));
                }
                for e in esquisses.iter().filter(|e| e["dof"].as_i64().unwrap_or_default() > 0) {
                    fautes.push(faute("esquisse-libre", json!({"nom": e["name"], "n": e["dof"]})));
                }
            }
        }
    }
    Ok(fautes)
}

/// Les contrôles que la pièce affichée réussit : l'exercice d'une leçon créée dans l'appli.
pub fn relever(mut lancer: impl FnMut(&str, Value) -> Result<Value, String>) -> Result<Vec<Controle>, String> {
    let mesures = lancer("inspect.measure", json!({}))?;
    let corps = liste(&mesures, "bodies");
    if corps.is_empty() {
        return Err("SANS_CORPS".into());
    }
    let e = Encombrement::de(corps);
    let mut controles = vec![Controle::Corps { nombre: corps.len() }, Controle::Dimensions { valeurs: triees(e.tailles()).map(centieme) }];
    let reponse = lancer("inspect.holes", json!({}))?;
    let trous = liste(&reponse, "holes");
    if let Some(diametre) = trous.first().and_then(|t| t["diameter"].as_f64())
        && trous.iter().all(|t| t["diameter"].as_f64().is_some_and(|d| (d - diametre).abs() < TOLERANCE))
    {
        let centre = trous.iter().all(|t| distance_a_l_axe(e.milieu(), point(&t["center"]), point(&t["axis"])) < TOLERANCE);
        controles.push(Controle::Trous { nombre: trous.len(), diametre: centieme(diametre), traversant: trous.iter().all(|t| t["through"] == true), centre });
    }
    let conception = lancer("document.inspect", json!({"bodies": "names"}))?;
    let esquisses = liste(&conception, "sketches");
    // Une forme libre (spline, trait sans cote) n'est jamais refaite à l'identique : pas de volume à exiger.
    if esquisses.iter().all(|s| s["dof"] == 0) {
        controles.push(Controle::Volume { valeur: centieme(mesures["total"]["volume_mm3"].as_f64().unwrap_or_default()) });
        controles.extend((!esquisses.is_empty()).then_some(Controle::EsquissesContraintes {}));
    }
    // La pièce modèle doit elle-même réussir : une esquisse ouverte ou une fonction en erreur se voit ici.
    match verifier(&controles, lancer)?.first() {
        None => Ok(controles),
        Some(f) => Err(f.code.into()),
    }
}

fn centieme(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

struct Encombrement {
    min: [f64; 3],
    max: [f64; 3],
}

impl Encombrement {
    fn de(corps: &[Value]) -> Self {
        let mut e = Self { min: [f64::INFINITY; 3], max: [f64::NEG_INFINITY; 3] };
        for c in corps {
            let (min, max) = (point(&c["bbox"]["min"]), point(&c["bbox"]["max"]));
            for i in 0..3 {
                e.min[i] = e.min[i].min(min[i]);
                e.max[i] = e.max[i].max(max[i]);
            }
        }
        e
    }

    fn tailles(&self) -> [f64; 3] {
        [0, 1, 2].map(|i| self.max[i] - self.min[i])
    }

    fn milieu(&self) -> [f64; 3] {
        [0, 1, 2].map(|i| (self.max[i] + self.min[i]) / 2.0)
    }
}

fn liste<'a>(v: &'a Value, cle: &str) -> &'a [Value] {
    v[cle].as_array().map_or(&[], Vec::as_slice)
}

fn point(v: &Value) -> [f64; 3] {
    [0, 1, 2].map(|i| v[i].as_f64().unwrap_or_default())
}

/// De la plus grande à la plus petite.
fn triees(mut d: [f64; 3]) -> [f64; 3] {
    d.sort_by(|a, b| b.total_cmp(a));
    d
}

fn ecrire(d: [f64; 3]) -> String {
    d.map(nombre_court).join(" × ")
}

/// Au centième, sans zéros inutiles.
fn nombre_court(x: f64) -> String {
    format!("{x:.2}").trim_end_matches('0').trim_end_matches('.').into()
}

/// `axe` est unitaire.
fn distance_a_l_axe(p: [f64; 3], origine: [f64; 3], axe: [f64; 3]) -> f64 {
    let v = [0, 1, 2].map(|i| p[i] - origine[i]);
    let le_long: f64 = (0..3).map(|i| v[i] * axe[i]).sum();
    (0..3).map(|i| (v[i] - le_long * axe[i]).powi(2)).sum::<f64>().sqrt()
}
