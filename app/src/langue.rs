//! Les textes de l'appli : un fichier `langues/<code>.json` par langue, à côté des leçons.

use std::collections::BTreeMap;
use std::path::Path;

pub type Langues = BTreeMap<String, BTreeMap<String, String>>;

/// Ajoute à `langues` les fichiers de `racine/langues` ; un texte déjà connu est remplacé.
pub fn lire(racine: &Path, langues: &mut Langues, erreurs: &mut Vec<String>) {
    for entree in std::fs::read_dir(racine.join("langues")).into_iter().flatten().flatten() {
        let f = entree.path();
        if f.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let code = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let textes = std::fs::read_to_string(&f).map_err(|e| e.to_string());
        match textes.and_then(|t| serde_json::from_str::<BTreeMap<String, String>>(t.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())) {
            Ok(t) => langues.entry(code).or_default().extend(t),
            Err(e) => erreurs.push(format!("langues/{code}.json : {e}")),
        }
    }
}
