//! Une leçon est un dossier avec un `lecon.json`, rangé ou non dans un autre : voir `lecons/README.md`.

use crate::gestes::Geste;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Version du format que cette appli sait lire.
const FORMAT: u32 = 1;

/// Familles de commandes permises : une leçon vient parfois de quelqu'un d'autre, elle ne doit
/// toucher ni aux fichiers, ni aux réglages, ni aux plugins.
const FAMILLES: [&str; 11] =
    ["sketch", "solid", "surface", "sheet", "construction", "parameters", "component", "joint", "appearance", "timeline", "view"];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lecon {
    format: u32,
    pub id: String,
    /// Place dans la liste ; sans numéro, à la fin.
    #[serde(default = "a_la_fin")]
    pub ordre: u32,
    /// Version de SolidCraft avec laquelle la leçon a été essayée.
    pub solidcraft: String,
    /// Le dossier où elle est rangée, s'il y en a un.
    #[serde(skip_deserializing)]
    pub dossier: Option<String>,
    #[serde(default)]
    auteur: Option<String>,
    pub titre: Texte,
    pub resume: Texte,
    pub etapes: Vec<Etape>,
    pub exercice: Exercice,
}

/// Le `dossier.json` d'un rangement ; sans lui, l'appli affiche le nom du dossier.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dossier {
    titre: Texte,
    #[serde(default = "a_la_fin")]
    ordre: u32,
}

fn a_la_fin() -> u32 {
    1000
}

/// Le même texte par langue (`fr`, `en`…) ; une seule suffit.
#[derive(Serialize, Deserialize)]
pub struct Texte(BTreeMap<String, String>);

impl Texte {
    /// Pour nommer un onglet : l'anglais, sinon la première langue venue.
    pub fn nom(&self) -> &str {
        self.0.get("en").or(self.0.values().next()).map_or("", String::as_str)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Etape {
    pub titre: Texte,
    /// Ce qui se passe et pourquoi.
    pub texte: Texte,
    /// Où cliquer pour le faire soi-même.
    pub ou: Texte,
    /// Les gestes montrés avec le pointeur, facultatifs.
    #[serde(default)]
    pub gestes: Vec<Geste>,
    /// Le résultat exact de l'étape.
    pub commandes: Vec<Commande>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commande {
    pub command: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exercice {
    pub enonce: Texte,
    pub controles: Vec<Controle>,
    #[serde(default)]
    reussi: Option<Texte>,
}

/// Ce que l'appli mesure sur la pièce de l'élève, en mm.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Controle {
    Corps { nombre: usize },
    /// Encombrement, dans n'importe quel ordre : la pièce peut être dessinée sur n'importe quel plan.
    Dimensions { valeurs: [f64; 3] },
    /// `centre` : l'axe du trou passe par le milieu de l'encombrement.
    Trous { nombre: usize, diametre: f64, traversant: bool, centre: bool },
    /// Entre les axes des deux trous les plus éloignés : attrape une répétition au mauvais pas.
    EcartDesTrous { valeur: f64 },
    /// Des paramètres créés par l'élève, chacun utilisé dans une cote.
    Parametres { noms: Vec<String> },
    /// Contrôlé seulement quand le reste est juste : attrape la matière en trop ou en moins.
    Volume { valeur: f64 },
    /// Au moins une esquisse, et plus aucun degré de liberté.
    EsquissesContraintes {},
}

impl Lecon {
    pub fn lire(dossier: &Path) -> Result<Self, String> {
        let texte = std::fs::read_to_string(dossier.join("lecon.json")).map_err(|e| format!("lecon.json : {e}"))?;
        Self::de(serde_json::from_str(&texte).map_err(|e| format!("lecon.json : {e}"))?)
    }

    pub fn de(brut: Value) -> Result<Self, String> {
        // Avant le reste : une leçon plus récente peut avoir des champs inconnus.
        if brut["format"].as_u64().is_some_and(|f| f > FORMAT.into()) {
            return Err("cette leçon demande une version plus récente de l'appli / this lesson needs a newer version of the app".into());
        }
        let lecon: Lecon = serde_json::from_value(brut).map_err(|e| format!("lecon.json : {e}"))?;
        for c in lecon.etapes.iter().flat_map(|e| &e.commandes) {
            permise(c)?;
        }
        lecon.etapes.iter().flat_map(|e| &e.gestes).try_for_each(permis)?;
        if lecon.etapes.is_empty() {
            return Err("aucune étape".into());
        }
        Ok(lecon)
    }
}

pub fn permise(c: &Commande) -> Result<(), String> {
    let famille = c.command.split('.').next().unwrap_or_default();
    if !FAMILLES.contains(&famille) || cite_un_fichier(&c.params) {
        return Err(format!("commande refusée dans une leçon : {}", c.command));
    }
    Ok(())
}

/// Un geste ne touche qu'aux outils de dessin : ni fichiers, ni préférences, ni plugins.
fn permis(g: &Geste) -> Result<(), String> {
    let (ok, quoi) = match g {
        Geste::Cliquer(r) => {
            let (genre, reste) = r.split_once(':').unwrap_or((r, ""));
            let ok = match genre {
                "toolbar" | "button" | "dropdown" => FAMILLES.contains(&reste.split('.').next().unwrap_or_default()),
                "family" | "panel" | "dialog" | "timeline" | "param" => true,
                _ => false,
            };
            (ok, r)
        }
        Geste::Touche(t) => (["Enter", "Escape", "Tab"].contains(&t.as_str()), t),
        _ => return Ok(()),
    };
    if ok { Ok(()) } else { Err(format!("geste refusé dans une leçon : {quoi}")) }
}

/// Un fichier se donne toujours en texte ; une liste (`path: [3, 7]`) désigne des courbes ou des pièces.
fn cite_un_fichier(v: &Value) -> bool {
    match v {
        Value::Object(o) => o.iter().any(|(k, v)| (!v.is_array() && ["path", "url", "file"].contains(&k.as_str())) || cite_un_fichier(v)),
        Value::Array(a) => a.iter().any(cite_un_fichier),
        _ => false,
    }
}

/// Ce que contient un dossier de leçons, et ce qui n'a pas pu être lu.
#[derive(Default)]
pub struct Contenu {
    pub lecons: Vec<Lecon>,
    pub dossiers: BTreeMap<String, Dossier>,
    pub erreurs: Vec<String>,
}

/// Lit les leçons posées dans `racine` et celles rangées un dossier plus bas. Un dossier absent est vide.
pub fn lister(racine: &Path) -> Contenu {
    let mut contenu = Contenu::default();
    for (nom, chemin) in sous_dossiers(racine) {
        if nom == "langues" {
            continue;
        }
        let rangees = sous_dossiers(&chemin);
        if chemin.join("lecon.json").exists() || rangees.is_empty() {
            contenu.ajouter(None, &nom, &chemin);
            continue;
        }
        if let Ok(t) = std::fs::read_to_string(chemin.join("dossier.json")) {
            match serde_json::from_str(&t) {
                Ok(d) => drop(contenu.dossiers.insert(nom.clone(), d)),
                Err(e) => contenu.erreurs.push(format!("{nom}/dossier.json : {e}")),
            }
        }
        for (lecon, chemin) in rangees {
            contenu.ajouter(Some(&nom), &lecon, &chemin);
        }
    }
    contenu
}

impl Contenu {
    fn ajouter(&mut self, dossier: Option<&str>, nom: &str, chemin: &Path) {
        match Lecon::lire(chemin) {
            Ok(l) => self.lecons.push(Lecon { dossier: dossier.map(String::from), ..l }),
            Err(e) => self.erreurs.push(format!("{}{nom} : {e}", dossier.map(|d| format!("{d}/")).unwrap_or_default())),
        }
    }
}

fn sous_dossiers(racine: &Path) -> Vec<(String, PathBuf)> {
    let entrees = std::fs::read_dir(racine).into_iter().flatten().flatten();
    entrees.filter(|e| e.path().is_dir()).map(|e| (e.file_name().to_string_lossy().into_owned(), e.path())).collect()
}
