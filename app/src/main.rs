//! KraftCours : apprendre SolidCraft. L'appli montre chaque geste dans SolidCraft avec son
//! pointeur animé, l'explique, puis donne un exercice qu'elle vérifie par des mesures. Sans IA.
//! Les leçons sont des dossiers (`lecons/`) : en ajouter une ne demande pas de recompiler.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use canal::Canal;
use gestes::Main;
use lecon::{Commande, Etape, Lecon};
use releve::Etat;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager};

mod anneau;
mod canal;
mod controles;
mod gestes;
mod indice;
mod langue;
mod lecon;
mod releve;

/// L'onglet SolidCraft de la démonstration, et un point de retour par étape déjà jouée :
/// `points[n]` est l'état juste avant l'étape `n`, avec la vue.
struct Demo {
    lecon: String,
    onglet: String,
    nom: String,
    points: Vec<Point>,
    pointeur: [f64; 2],
}

struct Point {
    checkpoint: Value,
    vue: Value,
}

/// La leçon que l'utilisateur est en train de créer : son onglet, et la conception après chaque étape,
/// avec un point de retour. `etats[0]` est la conception vide.
struct Creation {
    onglet: String,
    etats: Vec<(Etat, Value)>,
}

#[derive(Default)]
struct Session {
    canal: Option<Canal>,
    demo: Option<Demo>,
    creation: Option<Creation>,
    /// Réglages du pointeur de l'utilisateur, à lui rendre après la démonstration.
    pointeur: Option<Value>,
}

impl Session {
    /// Le canal vers SolidCraft : celui de la fenêtre ouverte, sinon on lance SolidCraft.
    fn canal(&mut self) -> Result<&mut Canal, String> {
        let vivant = self.canal.as_mut().is_some_and(|c| c.commande("document.revision", json!({})).is_ok());
        if !vivant {
            self.demo = None;
            self.creation = None;
            self.pointeur = None;
            self.canal = Some(match Canal::existant() {
                Some(c) => c,
                None => Canal::lancer()?,
            });
        }
        Ok(self.canal.as_mut().expect("canal ouvert"))
    }

    fn nouvel_onglet(&mut self, nom: &str) -> Result<String, String> {
        let canal = self.canal()?;
        // « Récupérer la conception non enregistrée ? » cacherait la zone de dessin. « Plus tard » garde tout.
        if !canal.requete("ui.recover", json!({}))?["dialog"].is_null() {
            canal.requete("ui.recover", json!({"action": "later"}))?;
        }
        let r = canal.commande("file.new", json!({"name": nom, "new_tab": true}))?;
        r["document_id"].as_str().map(String::from).ok_or_else(|| "SolidCraft n'a pas ouvert d'onglet".into())
    }

    fn montrer_pointeur(&mut self) -> Result<(), String> {
        let canal = self.canal()?;
        let avant = canal.requete("ui.agent_cursor", json!({}))?;
        canal.requete("ui.agent_cursor", json!({"show": true, "speed": 1, "follow_camera": true}))?;
        self.pointeur.get_or_insert(avant);
        Ok(())
    }

    fn rendre_pointeur(&mut self) {
        if let (Some(canal), Some(avant)) = (self.canal.as_mut(), self.pointeur.take()) {
            let _ = canal.requete("ui.agent_cursor", json!({"show": avant["show"], "speed": avant["speed"], "follow_camera": avant["follow_camera"]}));
        }
    }

    /// Revient juste avant l'étape `n`, si elle a déjà été jouée.
    fn revenir(&mut self, n: usize) -> Result<(), String> {
        self.canal()?;
        let demo = self.demo.as_mut().ok_or("DEMO_FERMEE")?;
        let canal = self.canal.as_mut().expect("canal ouvert");
        canal.commande("document.activate", json!({"document_id": demo.onglet})).map_err(|_| "DEMO_FERMEE")?;
        if let Some(point) = demo.points.get(n) {
            canal.commande("edit.restore_checkpoint", json!({"checkpoint": point.checkpoint}))?;
            canal.requete("ui.camera", point.vue.clone())?;
            demo.points.truncate(n); // ce point et les suivants sont consommés
        }
        Ok(())
    }

    /// Montre les gestes de l'étape, puis lance ses commandes. Rend le geste qui n'a pas pu être
    /// montré, s'il y en a un : l'étape est faite quand même.
    fn jouer(&mut self, app: &AppHandle, lecon: &Lecon, n: usize, lenteur: f64) -> Result<Option<String>, String> {
        let etape = lecon.etapes.get(n).ok_or("étape inconnue")?;
        self.canal()?;
        if n == 0 && self.demo.as_ref().is_none_or(|d| d.lecon != lecon.id) {
            let nom = format!("Demo – {}", lecon.titre.nom());
            let onglet = self.nouvel_onglet(&nom)?;
            self.demo = Some(Demo { lecon: lecon.id.clone(), onglet, nom, points: vec![], pointeur: CENTRE });
        }
        self.revenir(n)?;
        self.montrer_pointeur()?;
        let demo = self.demo.as_mut().filter(|d| d.lecon == lecon.id && d.points.len() == n).ok_or("DEMO_FERMEE")?;
        let canal = self.canal.as_mut().expect("canal ouvert");
        let vue = canal.requete("ui.camera", json!({}))?;
        let point = canal.commande("edit.checkpoint", json!({"internal": true}))?;
        demo.points.push(Point { checkpoint: point["checkpoint"].clone(), vue });
        montrer(app, canal, etape, &demo.nom, &point["checkpoint"], &mut demo.pointeur, lenteur)
    }

    /// L'onglet de la leçon en création, remis devant.
    fn creation(&mut self) -> Result<(&mut Canal, &mut Creation), String> {
        self.canal()?;
        let (canal, creation) = (self.canal.as_mut().expect("canal ouvert"), self.creation.as_mut().ok_or("DEMO_FERMEE")?);
        canal.commande("document.activate", json!({"document_id": creation.onglet})).map_err(|_| "DEMO_FERMEE")?;
        Ok((canal, creation))
    }

    fn commencer_creation(&mut self, titre: &str) -> Result<(), String> {
        self.rendre_pointeur();
        self.demo = None;
        let onglet = self.nouvel_onglet(titre)?;
        let depart = releve(self.canal()?)?;
        self.creation = Some(Creation { onglet, etats: vec![depart] });
        Ok(())
    }

    /// Retrouve la leçon commencée. Si son onglet n'existe plus (appli ou SolidCraft fermés), refait la
    /// pièce à partir des étapes gardées, vue comme à la dernière.
    fn reprendre_creation(&mut self, titre: &str, etapes: &[Vec<Commande>], vue: Option<Value>) -> Result<(), String> {
        if self.creation().is_ok_and(|(_, c)| c.etats.len() == etapes.len() + 1) {
            return Ok(());
        }
        etapes.iter().flatten().try_for_each(lecon::permise)?;
        self.commencer_creation(titre)?;
        let refaire = |s: &mut Self| {
            let (canal, creation) = s.creation()?;
            for commandes in etapes {
                for c in commandes {
                    canal.commande_directe(&c.command, c.params.clone()).map_err(|e| format!("{} : {e}", c.command))?;
                }
                creation.etats.push(releve(canal)?);
            }
            if let Some(v) = vue {
                canal.requete("ui.camera", v)?;
            }
            Ok(())
        };
        refaire(self).inspect_err(|_| self.creation = None)
    }

    /// Relève ce qui a changé depuis l'étape d'avant.
    fn relever(&mut self) -> Result<Value, String> {
        let (canal, creation) = self.creation()?;
        let apres = Etat::lire(canal)?;
        let avant = &creation.etats.last().expect("état de départ").0;
        let commandes = releve::commandes(avant, &apres);
        if commandes.is_empty() {
            return Err("RIEN_DE_NEUF".into());
        }
        let mut catalogue = std::collections::BTreeMap::<String, Vec<String>>::new();
        for c in canal.requete("engine.commands", json!({}))?.as_array().into_iter().flatten() {
            if let (Some(l), Some(id)) = (c["label"].as_str(), c["id"].as_str()) {
                catalogue.entry(l.into()).or_default().push(id.into());
            }
        }
        let outils = releve::outils(avant, &apres, &catalogue);
        let gestes = releve::gestes(avant, &apres, &outils);
        let point = point_de_retour(canal)?;
        creation.etats.push((apres, point));
        let vue = canal.requete("ui.camera", json!({}))?;
        Ok(json!({"commandes": commandes, "gestes": gestes, "outils": outils, "vue": vue}))
    }

    /// Remet la conception comme avant la dernière étape gardée.
    fn defaire_etape(&mut self) -> Result<(), String> {
        let (canal, creation) = self.creation()?;
        if creation.etats.len() > 1 {
            creation.etats.pop();
        }
        let point = &creation.etats.last().expect("état de départ").1;
        canal.commande("edit.restore_checkpoint", json!({"checkpoint": point, "keep": true})).map(drop)
    }

    /// Remontre dans un onglet à part l'étape qui manque à l'exercice affiché, puis y revient.
    /// Rend son numéro ; `None` si l'exercice est juste.
    fn indice(&mut self, app: &AppHandle, lecon: &Lecon, lenteur: f64) -> Result<Option<usize>, String> {
        let canal = self.canal()?;
        let eleve = canal.commande("document.revision", json!({}))?["document_id"].clone();
        let etat = canal.commande("document.inspect", json!({"bodies": "names"}))?;
        let esquisse = if etat["active_sketch"].is_null() { None } else { Some(canal.commande("sketch.inspect", json!({}))?) };
        let fautes = controles::verifier(&lecon.exercice.controles, |c, p| canal.commande(c, p))?;
        let Some(n) = indice::etape(lecon, &etat, esquisse.as_ref(), &fautes) else { return Ok(None) };
        let nom = format!("Hint – {}", lecon.titre.nom());
        let onglet = self.nouvel_onglet(&nom)?;
        let r = self.jouer_indice(app, lecon, n, &nom, lenteur);
        self.rendre_pointeur();
        // On ne ferme que l'onglet de l'indice, reconnu par son numéro.
        self.canal()?.commande("document.close", json!({"document_id": onglet, "then_activate": eleve, "discard": true}))?;
        r.map(|_| Some(n))
    }

    fn jouer_indice(&mut self, app: &AppHandle, lecon: &Lecon, n: usize, nom: &str, lenteur: f64) -> Result<(), String> {
        let canal = self.canal()?;
        for c in lecon.etapes[..n].iter().flat_map(|e| &e.commandes) {
            canal.commande_directe(&c.command, c.params.clone())?;
        }
        std::thread::sleep(Duration::from_millis(900)); // la vue finit de tourner
        self.montrer_pointeur()?;
        let canal = self.canal()?;
        let point = canal.commande("edit.checkpoint", json!({"internal": true}))?;
        montrer(app, canal, &lecon.etapes[n], nom, &point["checkpoint"], &mut CENTRE.clone(), lenteur)?;
        std::thread::sleep(Duration::from_millis(1800).mul_f64(lenteur)); // le temps de voir le résultat
        Ok(())
    }
}

fn point_de_retour(canal: &mut Canal) -> Result<Value, String> {
    Ok(canal.commande("edit.checkpoint", json!({"internal": true}))?["checkpoint"].clone())
}

/// La conception telle qu'elle est, et le point pour y revenir.
fn releve(canal: &mut Canal) -> Result<(Etat, Value), String> {
    Ok((Etat::lire(canal)?, point_de_retour(canal)?))
}

/// Où le pointeur commence.
const CENTRE: [f64; 2] = [800.0, 500.0];

/// Montre les gestes de l'étape, revient au point de retour, puis lance ses commandes. Rend le
/// geste qui n'a pas pu être montré.
fn montrer(app: &AppHandle, canal: &mut Canal, etape: &Etape, nom: &str, point: &Value, pointeur: &mut [f64; 2], lenteur: f64) -> Result<Option<String>, String> {
    anneau::devant(nom);
    let mut manque = None;
    if !etape.gestes.is_empty() {
        // Les positions données par SolidCraft ne comptent pas son réglage d'échelle d'interface.
        let zoom = canal.requete("ui.prefs", json!({})).ok().and_then(|r| r["ui_scale"].as_f64()).unwrap_or(1.0);
        let anneau = |p: Option<[f64; 2]>| anneau::montrer(app, nom, p.map(|[x, y]| [x * zoom, y * zoom]));
        let mut main = Main { canal: &mut *canal, position: *pointeur, lenteur, anneau: &anneau };
        manque = main.jouer(&etape.gestes).err();
        if manque.is_some() {
            // Un menu resté ouvert n'apparaît pas dans `ui.inspect`.
            main.canal.requete("ui.key", json!({"key": "Escape"}))?;
        }
        main.lacher()?;
        *pointeur = main.position;
        canal.commande_directe("edit.restore_checkpoint", json!({"checkpoint": point, "keep": true}))?;
    }
    for c in &etape.commandes {
        let r = if etape.gestes.is_empty() { canal.commande(&c.command, c.params.clone()) } else { canal.commande_directe(&c.command, c.params.clone()) };
        r.map_err(|e| format!("{} : {e}", c.command))?;
    }
    Ok(manque)
}

/// Les leçons livrées avec l'appli, puis celles que l'utilisateur a ajoutées. Une leçon ajoutée
/// remplace celle du même `id` : on peut mettre une leçon à jour sans attendre l'appli.
fn toutes(app: &AppHandle) -> Result<lecon::Contenu, String> {
    let mut tout = lecon::lister(&app.path().resource_dir().map_err(|e| e.to_string())?.join("lecons"));
    let ajoute = lecon::lister(&dossier_ajoute(app)?);
    tout.dossiers.extend(ajoute.dossiers);
    tout.erreurs.extend(ajoute.erreurs);
    for mut l in ajoute.lecons {
        if let Some(i) = tout.lecons.iter().position(|a| a.id == l.id) {
            let ancienne = tout.lecons.remove(i);
            l.dossier = l.dossier.or(ancienne.dossier); // posée en vrac, elle garde sa place
        }
        tout.lecons.push(l);
    }
    tout.lecons.sort_by_key(|l| l.ordre);
    Ok(tout)
}

fn trouver(app: &AppHandle, id: &str) -> Result<Lecon, String> {
    toutes(app)?.lecons.into_iter().find(|l| l.id == id).ok_or_else(|| format!("leçon inconnue : {id}"))
}

fn dossier_ajoute(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("lecons"))
}

fn fichier_progression(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("progression.json"))
}

fn fichier_brouillon(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("brouillon.json"))
}

/// Le travail bloquant (canal vers SolidCraft) hors du fil de la fenêtre.
async fn bloquant<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

fn avec_session<T>(app: &AppHandle, f: impl FnOnce(&mut Session) -> Result<T, String>) -> Result<T, String> {
    let etat = app.state::<Mutex<Session>>();
    let mut session = etat.lock().map_err(|e| e.to_string())?;
    f(&mut session)
}

#[tauri::command]
fn charger(app: AppHandle) -> Result<Value, String> {
    let lecon::Contenu { lecons, dossiers, mut erreurs } = toutes(&app)?;
    let mut langues = langue::Langues::new();
    for racine in [app.path().resource_dir().map_err(|e| e.to_string())?.join("lecons"), dossier_ajoute(&app)?] {
        langue::lire(&racine, &mut langues, &mut erreurs);
    }
    let progression: Value =
        std::fs::read_to_string(fichier_progression(&app)?).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!({}));
    let brouillon: Value = std::fs::read_to_string(fichier_brouillon(&app)?).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    Ok(json!({"brouillon": brouillon, "lecons": lecons, "dossiers": dossiers, "erreurs": erreurs, "langues": langues, "progression": progression}))
}

#[tauri::command]
fn enregistrer(app: AppHandle, progression: Value) -> Result<(), String> {
    let f = fichier_progression(&app)?;
    std::fs::create_dir_all(f.parent().expect("dossier")).and_then(|_| std::fs::write(&f, progression.to_string())).map_err(|e| e.to_string())
}

/// Ouvre l'explorateur sur le dossier où déposer des leçons et des langues.
#[tauri::command]
fn ouvrir_dossier(app: AppHandle) -> Result<(), String> {
    let d = dossier_ajoute(&app)?;
    std::fs::create_dir_all(d.join("langues")).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(&d).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Ouvre ou retrouve SolidCraft, et rend sa version.
#[tauri::command]
async fn connecter(app: AppHandle) -> Result<Value, String> {
    bloquant(move || avec_session(&app, |s| Ok(s.canal()?.requete("control.capabilities", json!({}))?["version"].clone()))).await
}

/// Joue l'étape `n` ; la rejoue si elle l'a déjà été.
#[tauri::command]
async fn jouer(app: AppHandle, id: String, n: usize, lenteur: f64) -> Result<Option<String>, String> {
    bloquant(move || {
        let lecon = trouver(&app, &id)?;
        avec_session(&app, |s| s.jouer(&app, &lecon, n, lenteur.clamp(0.25, 4.0)))
    })
    .await
}

/// Remet la conception comme elle était juste avant l'étape `n`.
#[tauri::command]
async fn revenir(app: AppHandle, n: usize) -> Result<(), String> {
    bloquant(move || avec_session(&app, |s| s.revenir(n))).await
}

/// Oublie la démonstration en cours : la suivante aura son propre onglet.
#[tauri::command]
async fn oublier_demo(app: AppHandle) -> Result<(), String> {
    bloquant(move || {
        avec_session(&app, |s| {
            s.rendre_pointeur();
            s.demo = None;
            Ok(())
        })
    })
    .await
}

/// Ouvre un onglet vide pour l'exercice.
#[tauri::command]
async fn exercice(app: AppHandle, id: String) -> Result<(), String> {
    bloquant(move || {
        let lecon = trouver(&app, &id)?;
        avec_session(&app, |s| {
            s.rendre_pointeur();
            s.nouvel_onglet(lecon.titre.nom())?;
            anneau::devant(lecon.titre.nom());
            Ok(())
        })
    })
    .await
}

/// Remontre l'étape qui manque à l'exercice affiché.
#[tauri::command]
async fn indice(app: AppHandle, id: String, lenteur: f64) -> Result<Option<usize>, String> {
    bloquant(move || {
        let lecon = trouver(&app, &id)?;
        avec_session(&app, |s| s.indice(&app, &lecon, lenteur.clamp(0.25, 4.0)))
    })
    .await
}

/// Vérifie la conception affichée dans SolidCraft.
#[tauri::command]
async fn verifier(app: AppHandle, id: String) -> Result<Vec<controles::Faute>, String> {
    bloquant(move || {
        let lecon = trouver(&app, &id)?;
        avec_session(&app, |s| {
            let canal = s.canal()?;
            controles::verifier(&lecon.exercice.controles, |c, p| canal.commande(c, p))
        })
    })
    .await
}

#[tauri::command]
async fn creer_commencer(app: AppHandle, titre: String) -> Result<(), String> {
    bloquant(move || avec_session(&app, |s| s.commencer_creation(&titre))).await
}

#[tauri::command]
async fn creer_reprendre(app: AppHandle, titre: String, etapes: Vec<Vec<Commande>>, vue: Option<Value>) -> Result<(), String> {
    bloquant(move || avec_session(&app, |s| s.reprendre_creation(&titre, &etapes, vue))).await
}

/// Garde sur le disque la leçon en cours de création ; sans brouillon, efface le fichier.
#[tauri::command]
fn garder_brouillon(app: AppHandle, brouillon: Option<Value>) -> Result<(), String> {
    let f = fichier_brouillon(&app)?;
    let r = match brouillon {
        // Écrit à côté puis renommé : une coupure ne laisse jamais un brouillon à moitié écrit.
        Some(b) => {
            let neuf = f.with_extension("tmp");
            std::fs::create_dir_all(f.parent().expect("dossier")).and_then(|_| std::fs::write(&neuf, b.to_string())).and_then(|_| std::fs::rename(&neuf, &f))
        }
        None if f.exists() => std::fs::remove_file(&f),
        None => Ok(()),
    };
    r.map_err(|e| e.to_string())
}

#[tauri::command]
async fn creer_etape(app: AppHandle) -> Result<Value, String> {
    bloquant(move || avec_session(&app, Session::relever)).await
}

#[tauri::command]
async fn creer_defaire(app: AppHandle) -> Result<(), String> {
    bloquant(move || avec_session(&app, Session::defaire_etape)).await
}

/// Mesure la pièce affichée : ce sont les contrôles de l'exercice.
#[tauri::command]
async fn creer_mesurer(app: AppHandle) -> Result<Vec<lecon::Controle>, String> {
    bloquant(move || {
        avec_session(&app, |s| {
            let (canal, _) = s.creation()?;
            controles::relever(|c, p| canal.commande(c, p))
        })
    })
    .await
}

/// Écrit la leçon dans le dossier des leçons ajoutées, sans jamais en remplacer une. Rend son `id`.
#[tauri::command]
fn creer_enregistrer(app: AppHandle, mut lecon: Value, dossier: Option<String>) -> Result<String, String> {
    let base = lecon["id"].as_str().filter(|i| nom_de_dossier(i)).ok_or("nom de leçon refusé")?.to_owned();
    let mut ou = dossier_ajoute(&app)?;
    if let Some(d) = dossier {
        ou.push(Some(d).filter(|d| nom_de_dossier(d)).ok_or("nom de dossier refusé")?);
    }
    let pris: Vec<String> = toutes(&app)?.lecons.into_iter().map(|l| l.id).collect();
    let id = std::iter::once(base.clone()).chain((2..).map(|n| format!("{base}-{n}"))).find(|i| !pris.contains(i) && !ou.join(i).exists());
    let id = id.expect("un nom libre");
    lecon["id"] = json!(id);
    let texte = serde_json::to_string_pretty(&lecon).map_err(|e| e.to_string())?;
    Lecon::de(lecon)?;
    let ou = ou.join(&id);
    std::fs::create_dir_all(&ou).and_then(|_| std::fs::write(ou.join("lecon.json"), texte + "\n")).map_err(|e| e.to_string())?;
    Ok(id)
}

fn nom_de_dossier(nom: &str) -> bool {
    !nom.is_empty() && nom.chars().all(|c| c.is_alphanumeric() || " -_".contains(c)) && nom.trim() == nom
}

/// Comme `minHeight` dans `tauri.conf.json`.
const MIN_HAUTEUR: f64 = 440.0;

/// En bas à gauche : la barre d'outils, les fenêtres d'outil et l'historique de SolidCraft restent visibles.
/// Sur un petit écran, l'appli est moins haute pour ne pas couvrir la barre d'outils.
fn placer(app: &AppHandle) -> tauri::Result<()> {
    let Some(f) = app.get_webview_window("main") else { return Ok(()) };
    let Some(ecran) = f.primary_monitor()? else { return Ok(()) };
    let (zone, e) = (ecran.work_area(), ecran.scale_factor());
    let bas = zone.position.y + zone.size.height as i32 - (62.0 * e) as i32;
    let trop = f.outer_size()?.height as i32 - (bas - zone.position.y - (160.0 * e) as i32);
    if trop > 0 {
        let dedans = f.inner_size()?;
        let hauteur = (dedans.height as i32 - trop).max((MIN_HAUTEUR * e) as i32) as u32;
        f.set_size(tauri::PhysicalSize::new(dedans.width, hauteur))?;
    }
    let taille = f.outer_size()?;
    f.set_position(tauri::PhysicalPosition::new(zone.position.x + (8.0 * e) as i32, (bas - taille.height as i32).max(zone.position.y)))
}

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(Session::default()))
        .invoke_handler(tauri::generate_handler![
            charger, enregistrer, ouvrir_dossier, connecter, jouer, revenir, oublier_demo, exercice, indice, verifier,
            creer_commencer, creer_reprendre, garder_brouillon, creer_etape, creer_defaire, creer_mesurer, creer_enregistrer
        ])
        .setup(|app| {
            placer(app.handle())?;
            Ok(anneau::creer(app.handle())?)
        })
        .build(tauri::generate_context!())
        .expect("fenêtre de l'appli")
        .run(|app, evenement| match evenement {
            // L'anneau est aussi une fenêtre : sans lui, l'appli s'arrêterait toute seule.
            tauri::RunEvent::WindowEvent { label, event: tauri::WindowEvent::Destroyed, .. } if label == "main" => app.exit(0),
            tauri::RunEvent::Exit => {
                let _ = avec_session(app, |s| {
                    s.rendre_pointeur();
                    Ok(())
                });
            }
            _ => {}
        });
}

/// À relancer à chaque nouvelle version de SolidCraft : `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::Path;

    const LECTURES: [&str; 5] = ["document.inspect", "inspect.measure", "inspect.holes", "parameters.list", "timeline.export_script"];

    fn racine() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../lecons")
    }

    /// Lance les commandes puis les lectures dans `solidcraft-cli` ; rend les réponses des lectures.
    fn lancer(nom: &str, commandes: &[Commande]) -> HashMap<&'static str, Value> {
        let mut script: Vec<Value> = commandes.iter().map(|c| json!(c)).collect();
        script.extend(LECTURES.map(|c| json!({"command": c, "params": {}})));
        let base = std::env::temp_dir().join(format!("cours-{}-{nom}", std::process::id()));
        let (entree, sortie) = (base.with_extension("json"), base.with_extension("out.json"));
        std::fs::write(&entree, json!({"commands": script}).to_string()).unwrap();
        let r = std::process::Command::new("solidcraft-cli").arg("run").arg(&entree).args(["--results", "--json-out"]).arg(&sortie).output();
        let r = r.expect("solidcraft-cli");
        assert!(r.status.success(), "{nom} : {}", String::from_utf8_lossy(&r.stderr));
        let v: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(&sortie).unwrap()).unwrap();
        let _ = (std::fs::remove_file(entree), std::fs::remove_file(sortie));
        LECTURES.into_iter().zip(v.into_iter().skip(commandes.len())).collect()
    }

    /// Chaque leçon se lit, sa démonstration se joue, et ses essais donnent les fautes attendues.
    #[test]
    fn toutes_les_lecons() {
        let lecon::Contenu { lecons, dossiers, erreurs } = lecon::lister(&racine());
        assert!(erreurs.is_empty(), "{erreurs:?}");
        assert!(!lecons.is_empty());
        for l in &lecons {
            let rangement = l.dossier.as_deref().filter(|d| dossiers.contains_key(*d)).unwrap_or_else(|| panic!("{} : mal rangée", l.id));
            let demo: Vec<Commande> = l.etapes.iter().flat_map(|e| e.commandes.clone()).collect();
            let etat = lancer(&format!("{}-demo", l.id), &demo);
            assert!(etat["document.inspect"]["active_sketch"].is_null(), "{} : esquisse restée ouverte", l.id);

            #[derive(serde::Deserialize)]
            struct Essai {
                nom: String,
                commandes: Vec<Commande>,
                fautes: Vec<String>,
            }
            let essais: Vec<Essai> = serde_json::from_str(&std::fs::read_to_string(racine().join(rangement).join(&l.id).join("essais.json")).unwrap()).unwrap();
            assert!(essais.iter().any(|e| e.fautes.is_empty()), "{} : aucun essai réussi", l.id);
            for e in essais {
                let etat = lancer(&format!("{}-{}", l.id, e.nom), &e.commandes);
                let fautes = controles::verifier(&l.exercice.controles, |c, _| Ok(etat[c].clone())).unwrap();
                let codes: Vec<&str> = fautes.iter().map(|f| f.code).collect();
                assert_eq!(codes, e.fautes, "{} / {}", l.id, e.nom);
            }
        }
    }

    /// Une leçon refaite étape par étape puis relevée donne la même pièce, et réussit ses propres contrôles.
    #[test]
    fn lecon_relevee_puis_rejouee() {
        let lire = |nom: &str, commandes: &[Commande]| {
            let r = lancer(nom, commandes);
            Etat::de(&r["timeline.export_script"], &r["document.inspect"]).unwrap()
        };
        for id in ["debuter/plaque-percee", "aller-plus-loin/parametres", "formes/poche"] {
            let lecon = Lecon::lire(&racine().join(id)).unwrap();
            let nom = |n: usize| format!("{}-releve-{n}", lecon.id);
            let (mut faites, mut relevees, mut avant) = (Vec::new(), Vec::new(), Etat::default());
            for (n, e) in lecon.etapes.iter().enumerate() {
                faites.extend(e.commandes.clone());
                let apres = lire(&nom(n), &faites);
                relevees.extend(releve::commandes(&avant, &apres));
                let rejouee = lire(&nom(n), &relevees);
                assert_eq!(json!(rejouee.script), json!(apres.script), "{id}, étape {n}");
                assert_eq!(rejouee.ouverte, apres.ouverte, "{id}, étape {n}");
                avant = apres;
            }
            let etat = lancer(&nom(99), &relevees);
            let controles = controles::relever(|c, _| Ok(etat[c].clone())).unwrap();
            assert!(controles.len() >= 3, "{id}");
        }
    }

    /// Les langues livrées ont les mêmes textes, avec les mêmes valeurs à remplir.
    #[test]
    fn langues_completes() {
        let (mut langues, mut erreurs) = (langue::Langues::new(), Vec::new());
        langue::lire(&racine(), &mut langues, &mut erreurs);
        assert!(erreurs.is_empty(), "{erreurs:?}");
        let valeurs = |t: &str| t.split('{').skip(1).filter_map(|m| Some(m.split_once('}')?.0.to_owned())).collect::<std::collections::BTreeSet<_>>();
        for (code, textes) in &langues {
            for (cle, anglais) in &langues["en"] {
                let t = textes.get(cle).unwrap_or_else(|| panic!("{code} : il manque {cle}"));
                assert_eq!(valeurs(t), valeurs(anglais), "{code} / {cle}");
            }
        }
    }

    #[test]
    fn refuse_une_lecon_dangereuse_ou_trop_recente() {
        let base = std::env::temp_dir().join(format!("cours-refus-{}", std::process::id()));
        let source: Value = serde_json::from_str(&std::fs::read_to_string(racine().join("debuter/plaque-percee/lecon.json")).unwrap()).unwrap();
        let lire = |nom: &str, v: &Value| {
            let d = base.join(nom);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("lecon.json"), v.to_string()).unwrap();
            Lecon::lire(&d).err().unwrap_or_default()
        };
        let mut v = source.clone();
        v["etapes"][0]["commandes"][0]["command"] = json!("file.save");
        assert!(lire("fichier", &v).contains("refusée"));
        let mut v = source.clone();
        for p in [json!({"a": [{"path": "C:/x"}]}), json!({"file": "C:/x"}), json!({"path": [{"path": "C:/x"}]})] {
            v["etapes"][0]["commandes"][0]["params"] = p;
            assert!(lire("chemin", &v).contains("refusée"));
        }
        v["etapes"][0]["commandes"][0]["params"] = json!({"path": [3, 7]});
        assert_eq!(lire("liste", &v), "");
        for repere in ["appbar:file", "titlebar:preferences", "toolbar:plugin_entry:x:y", "toolbar:file.open", "row:Body1"] {
            let mut v = source.clone();
            v["etapes"][0]["gestes"] = json!([{"cliquer": repere}]);
            assert!(lire("geste", &v).contains("geste refusé"), "{repere}");
        }
        let mut v = source.clone();
        v["titre"] = json!({"de": "Platte"});
        assert_eq!(lire("une-langue", &v), "");
        let mut v = source.clone();
        v["format"] = json!(2);
        v["nouveau"] = json!(true);
        assert!(lire("format", &v).contains("plus récente"));
        std::fs::remove_dir_all(&base).unwrap();
    }
}
