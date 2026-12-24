//! Pilote SolidCraft par son canal de contrôle local (`docs/control-protocol.md` de SolidCraft) :
//! une ligne JSON par requête, jeton de la session dans %LOCALAPPDATA%\SolidCraft\control.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Port demandé quand c'est l'appli qui lance SolidCraft.
const PORT_LANCEMENT: u16 = 47811;

fn dossier_donnees() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("SolidCraft"))
}

pub struct Canal {
    flux: BufReader<TcpStream>,
    id: u64,
    jeton: Option<String>,
}

impl Canal {
    fn ouvrir(port: u16) -> Option<Canal> {
        let jeton = std::fs::read_to_string(dossier_donnees()?.join("control").join(format!("{port}.token"))).ok()?;
        Canal::avec_jeton(port, &jeton)
    }

    fn avec_jeton(port: u16, jeton: &str) -> Option<Canal> {
        let flux = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(2)).ok()?;
        flux.set_read_timeout(Some(Duration::from_secs(120))).ok()?;
        let mut c = Canal { flux: BufReader::new(flux), id: 0, jeton: Some(jeton.trim().to_owned()) };
        // Le jeton peut être celui d'une session terminée : on vérifie qu'il est accepté.
        c.requete("document.revision", json!({})).ok()?;
        Some(c)
    }

    /// Le SolidCraft déjà ouvert (port du fichier de découverte), s'il y en a un.
    /// Les variables servent aux essais, sur une fenêtre à part.
    pub fn existant() -> Option<Canal> {
        if let (Ok(port), Ok(jeton)) = (std::env::var("COURS_PORT"), std::env::var("COURS_JETON")) {
            return Canal::avec_jeton(port.parse().ok()?, &jeton);
        }
        let port = std::fs::read_to_string(dossier_donnees()?.join("control").join("current.port")).ok()?;
        Canal::ouvrir(port.trim().parse().ok()?)
    }

    /// Lance SolidCraft avec son canal sur `PORT_LANCEMENT` et attend qu'il réponde.
    pub fn lancer() -> Result<Canal, String> {
        use std::os::windows::process::CommandExt;
        // Détaché : SolidCraft reste ouvert quand on ferme l'appli.
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        let exe = ["solidcraft", r"C:\Program Files\SolidCraft\solidcraft.exe"];
        let lance = exe.iter().any(|e| {
            std::process::Command::new(e)
                .args(["--control", &PORT_LANCEMENT.to_string()])
                .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
                .spawn()
                .is_ok()
        });
        if !lance {
            return Err("SolidCraft introuvable : installez-le ou ouvrez-le vous-même".into());
        }
        let debut = Instant::now();
        while debut.elapsed() < Duration::from_secs(90) {
            if let Some(c) = Canal::ouvrir(PORT_LANCEMENT) {
                return Ok(c);
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        Err("SolidCraft ne répond pas après 90 s".into())
    }

    pub fn requete(&mut self, methode: &str, params: Value) -> Result<Value, String> {
        self.id += 1;
        let mut req = json!({"id": self.id, "method": methode, "params": params});
        if let Some(j) = self.jeton.take() {
            req["token"] = json!(j);
        }
        let flux = self.flux.get_mut();
        writeln!(flux, "{req}").and_then(|_| flux.flush()).map_err(|e| format!("SolidCraft : {e}"))?;
        loop {
            let mut ligne = String::new();
            if self.flux.read_line(&mut ligne).map_err(|e| format!("SolidCraft : {e}"))? == 0 {
                return Err("SolidCraft a fermé la connexion".into());
            }
            let rep: Value = serde_json::from_str(&ligne).map_err(|e| format!("SolidCraft : réponse illisible ({e})"))?;
            if rep["id"] != self.id {
                continue; // ligne d'événement ou réponse d'une autre requête
            }
            return if rep["ok"] == true {
                Ok(rep["result"].clone())
            } else {
                Err(rep["error"].as_str().unwrap_or("erreur inconnue").to_owned())
            };
        }
    }

    pub fn commande(&mut self, commande: &str, params: Value) -> Result<Value, String> {
        self.requete("engine.execute", json!({"command": commande, "params": params}))
    }

    /// Sans le trajet du pointeur vers le bouton de la commande.
    pub fn commande_directe(&mut self, commande: &str, params: Value) -> Result<Value, String> {
        self.requete("engine.execute", json!({"command": commande, "params": params, "animate": false}))
    }
}
