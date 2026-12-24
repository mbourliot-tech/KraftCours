//! Joue dans SolidCraft les gestes de l'utilisateur, avec le pointeur animé et à un rythme qu'on
//! peut suivre. Les gestes servent à montrer : l'étape remet ensuite la conception au point de
//! départ et lance ses commandes exactes, donc un bouton déplacé ne fausse pas la leçon.

use crate::canal::Canal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Geste {
    /// Un bouton, un champ ou une option, par son repère `ui.handles` (`toolbar:solid.extrude`).
    Cliquer(String),
    /// Un plan de l'origine : XY, XZ ou YZ.
    Plan(String),
    /// Un point de l'esquisse ouverte, en mm.
    Esquisse([f64; 2]),
    /// Un point de la pièce, en mm.
    Point([f64; 3]),
    /// Remplace le contenu du champ actif.
    Taper(String),
    /// Tourne la vue jusqu'à ces angles, en degrés : lacet (0 : de face) et hauteur.
    Tourner([f64; 2]),
    /// Une touche : `Enter`, `Escape`…
    Touche(String),
}

/// Trajet du pointeur, puis arrêt sur la cible avant le clic, puis temps de voir le résultat.
const TRAJET: Duration = Duration::from_millis(700);
const ARRET: Duration = Duration::from_millis(1000);
const APRES: Duration = Duration::from_millis(900);
const PAS: u32 = 28;

/// Le pointeur, et sa dernière position.
pub struct Main<'a> {
    pub canal: &'a mut Canal,
    pub position: [f64; 2],
    /// Multiplie les durées : 1 est le rythme normal, plus grand est plus lent.
    pub lenteur: f64,
    /// Entoure l'endroit visé, ou range l'anneau.
    pub anneau: &'a dyn Fn(Option<[f64; 2]>),
}

impl Main<'_> {
    fn attendre(&self, duree: Duration) {
        sleep(duree.mul_f64(self.lenteur));
    }

    pub fn jouer(&mut self, gestes: &[Geste]) -> Result<(), String> {
        let r = gestes.iter().try_for_each(|g| self.geste(g));
        (self.anneau)(None);
        r
    }

    fn geste(&mut self, geste: &Geste) -> Result<(), String> {
        let cible = match geste {
            Geste::Cliquer(repere) => self.repere_visible(repere)?,
            Geste::Plan(p) => self.lieu(json!({"plane": p}))?,
            Geste::Esquisse(p) => self.lieu(json!({"sketch": p}))?,
            Geste::Point(p) => self.lieu(json!({"world": p}))?,
            Geste::Taper(texte) => {
                self.canal.requete("ui.key", json!({"key": "A", "ctrl": true}))?;
                for c in texte.chars() {
                    self.canal.requete("ui.text", json!({"text": c}))?;
                    self.attendre(Duration::from_millis(250));
                }
                self.attendre(APRES);
                return Ok(());
            }
            Geste::Tourner(angles) => {
                let vue = self.canal.requete("ui.camera", json!({}))?;
                let but = angles.map(f64::to_radians);
                let depart = [&vue["yaw"], &vue["pitch"]].map(|v| v.as_f64().unwrap_or_default());
                for i in 1..=PAS {
                    let t = f64::from(i) / f64::from(PAS);
                    let [yaw, pitch] = [0, 1].map(|k| depart[k] + (but[k] - depart[k]) * t);
                    self.canal.requete("ui.camera", json!({"yaw": yaw, "pitch": pitch}))?;
                    self.attendre(TRAJET * 2 / PAS);
                }
                self.attendre(APRES);
                return Ok(());
            }
            Geste::Touche(t) => {
                self.canal.requete("ui.key", json!({"key": t}))?;
                self.attendre(APRES);
                return Ok(());
            }
        };
        self.cliquer(cible)
    }

    fn cliquer(&mut self, cible: [f64; 2]) -> Result<(), String> {
        self.ecarter_bulle(cible)?;
        (self.anneau)(Some(cible));
        self.aller(cible)?;
        self.attendre(ARRET);
        self.canal.requete("ui.click", json!({"x": cible[0], "y": cible[1]}))?;
        (self.anneau)(None);
        self.attendre(APRES);
        Ok(())
    }

    /// Ferme la bulle d'aide de SolidCraft si elle recouvre la cible : elle prendrait le clic, et
    /// ouvrirait la liste des messages.
    fn ecarter_bulle(&mut self, cible: [f64; 2]) -> Result<(), String> {
        // La croix est en haut à droite d'une bulle de 360 points de large.
        if let Ok(croix) = self.repere("toast:status:close", 0) {
            let [dx, dy] = [0, 1].map(|k| cible[k] - croix[k]);
            if (-355.0..=25.0).contains(&dx) && (-25.0..=90.0).contains(&dy) {
                self.canal.requete("ui.click", json!({"x": croix[0], "y": croix[1]}))?;
            }
        }
        Ok(())
    }

    fn aller(&mut self, cible: [f64; 2]) -> Result<(), String> {
        let depart = self.position;
        for i in 1..=PAS {
            let t = f64::from(i) / f64::from(PAS);
            let t = t * t * (3.0 - 2.0 * t); // départ et arrivée en douceur
            let [x, y] = [0, 1].map(|k| depart[k] + (cible[k] - depart[k]) * t);
            self.canal.requete("ui.move", json!({"x": x, "y": y}))?;
            self.attendre(TRAJET / PAS);
        }
        self.position = cible;
        Ok(())
    }

    /// Un repère, même si la barre d'outils le cache : sur un écran étroit, SolidCraft replie des
    /// groupes de boutons ; et l'élève a pu laisser un autre onglet ouvert.
    fn repere_visible(&mut self, nom: &str) -> Result<[f64; 2], String> {
        if !["toolbar:", "button:", "family:"].iter().any(|p| nom.starts_with(p)) {
            if nom.starts_with("dialog:") && self.repere(nom, 700).is_err() {
                self.defiler(nom)?;
            }
            return self.repere(nom, 2000);
        }
        if let Ok(p) = self.repere(nom, 700) {
            return Ok(p);
        }
        if let Some(p) = self.deplier(nom)? {
            return Ok(p);
        }
        let (cle, onglet) = match self.repere("tab:SKETCH", 0) {
            Ok(p) => ("panel:SKETCH:", p),
            Err(_) => ("panel:MODEL:", self.repere("tab:MODEL", 0)?),
        };
        if self.canal.requete("ui.handles", json!({"prefix": cle}))?.as_array().is_none_or(Vec::is_empty) {
            self.cliquer(onglet)?;
            if let Ok(p) = self.repere(nom, 700) {
                return Ok(p);
            }
            if let Some(p) = self.deplier(nom)? {
                return Ok(p);
            }
        }
        self.fouiller(cle, nom)?.ok_or_else(|| format!("bouton introuvable : {nom}"))
    }

    /// Fait défiler la fenêtre d'un outil, vers le bas puis vers le haut, jusqu'à voir le champ : sur un
    /// petit écran, elle n'en montre qu'une partie.
    fn defiler(&mut self, nom: &str) -> Result<(), String> {
        const CRAN: f64 = 80.0;
        let (Ok(haut), Ok(bas)) = (self.repere("dialog:title", 1300), self.repere("dialog:ok", 0)) else { return Ok(()) };
        let [x, y] = [haut[0], (haut[1] + bas[1]) / 2.0];
        self.aller([x, y])?;
        for i in 0..30 {
            if self.repere(nom, 100).is_ok() {
                break;
            }
            let delta = if i < 10 { -CRAN } else { CRAN };
            self.canal.requete("ui.scroll", json!({"x": x, "y": y, "delta": delta}))?;
            self.attendre(Duration::from_millis(250));
        }
        Ok(())
    }

    /// Cherche un outil rangé dans un menu (« Créer », « Modifier »…) ou dans un de ses sous-menus.
    /// Les lignes qui ouvrent un sous-menu n'ont pas de repère : on les survole une à une.
    fn fouiller(&mut self, panneaux: &str, nom: &str) -> Result<Option<[f64; 2]>, String> {
        const PAS_LIGNE: f64 = 15.0; // une demi-ligne
        let Some(entree) = nom.strip_prefix("toolbar:").map(|c| format!("dropdown:{c}")) else { return Ok(None) };
        let liste = self.canal.requete("ui.handles", json!({"prefix": panneaux}))?;
        for g in liste.as_array().into_iter().flatten() {
            let Some(p) = coordonnees(&g["x"], &g["y"]) else { continue };
            self.canal.requete("ui.click", json!({"x": p[0], "y": p[1]}))?;
            let mut ligne = None;
            let mut trouve = self.repere(&entree, 300).is_ok();
            for i in 2..24 {
                if trouve {
                    break;
                }
                let y = p[1] + PAS_LIGNE * f64::from(i);
                self.canal.requete("ui.move", json!({"x": p[0], "y": y}))?;
                trouve = self.repere(&entree, 100).is_ok();
                ligne = Some([p[0], y]);
            }
            self.canal.requete("ui.key", json!({"key": "Escape"}))?;
            if trouve {
                // On le refait lentement, pour l'élève.
                self.cliquer(p)?;
                if let Some(l) = ligne {
                    (self.anneau)(Some(l));
                    self.aller(l)?;
                    self.attendre(ARRET);
                }
                return self.repere(&entree, 2000).map(Some);
            }
        }
        Ok(None)
    }

    /// Cherche `nom` dans les groupes repliés, puis montre l'ouverture de celui qui le contient.
    fn deplier(&mut self, nom: &str) -> Result<Option<[f64; 2]>, String> {
        let groupes = self.canal.requete("ui.handles", json!({"prefix": "collapsed:"}))?;
        for g in groupes.as_array().into_iter().flatten() {
            let Some(p) = coordonnees(&g["x"], &g["y"]) else { continue };
            self.canal.requete("ui.click", json!({"x": p[0], "y": p[1]}))?;
            let dedans = self.repere(nom, 400).is_ok();
            self.canal.requete("ui.key", json!({"key": "Escape"}))?;
            if dedans {
                self.cliquer(p)?;
                return self.repere(nom, 2000).map(Some);
            }
        }
        Ok(None)
    }

    /// Un menu met un instant à s'ouvrir : on attend un peu que le repère apparaisse.
    fn repere(&mut self, nom: &str, patience_ms: u64) -> Result<[f64; 2], String> {
        let debut = Instant::now();
        loop {
            let liste = self.canal.requete("ui.handles", json!({"prefix": nom}))?;
            if let Some(h) = liste.as_array().into_iter().flatten().find(|h| h["name"] == nom) {
                return coordonnees(&h["x"], &h["y"]).ok_or_else(|| format!("repère {nom} sans position"));
            }
            if debut.elapsed() > Duration::from_millis(patience_ms) {
                return Err(format!("bouton introuvable : {nom}"));
            }
            sleep(Duration::from_millis(150));
        }
    }

    fn lieu(&mut self, ou: Value) -> Result<[f64; 2], String> {
        let p = self.canal.requete("ui.at", ou.clone())?;
        coordonnees(&p[0], &p[1]).ok_or_else(|| format!("point hors de l'écran : {ou}"))
    }

    /// Ferme ce qu'un geste a pu laisser ouvert (menu, fenêtre d'outil).
    pub fn lacher(&mut self) -> Result<(), String> {
        for _ in 0..4 {
            let etat = self.canal.requete("ui.inspect", json!({}))?;
            if etat["dialog"].is_null() && etat["tool"].is_null() {
                break;
            }
            self.canal.requete("ui.key", json!({"key": "Escape"}))?;
        }
        Ok(())
    }
}

fn coordonnees(x: &Value, y: &Value) -> Option<[f64; 2]> {
    Some([x.as_f64()?, y.as_f64()?])
}
