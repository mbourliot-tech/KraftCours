//! L'anneau qui entoure l'endroit à cliquer : une petite fenêtre transparente posée sur celle de
//! SolidCraft, qui laisse passer la souris. SolidCraft n'a pas de surbrillance à commander.

use std::time::Duration;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};
use windows::Win32::Foundation::{HWND, LPARAM, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW, IsIconic, IsWindowVisible, SetForegroundWindow};
use windows::core::BOOL;

const FENETRE: &str = "anneau";
const TAILLE: f64 = 90.0;
/// Hors de tous les écrans : la cacher puis la montrer prendrait le clavier à SolidCraft.
const AILLEURS: PhysicalPosition<i32> = PhysicalPosition::new(-20000, -20000);

pub fn creer(app: &AppHandle) -> tauri::Result<()> {
    let f = WebviewWindowBuilder::new(app, FENETRE, WebviewUrl::App("anneau.html".into()))
        .inner_size(TAILLE, TAILLE)
        .position(-20000.0, -20000.0)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .focusable(false)
        .build()?;
    f.set_position(AILLEURS)?; // la place donnée à la création est ramenée à l'écran
    f.set_ignore_cursor_events(true)
}

/// Entoure `point` (en points de l'interface de SolidCraft) dans la fenêtre qui montre la
/// conception `nom` ; sans point, range l'anneau. Un simple repère : jamais d'erreur.
pub fn montrer(app: &AppHandle, nom: &str, point: Option<[f64; 2]>) {
    let Some(f) = app.get_webview_window(FENETRE) else { return };
    let position = point.and_then(|p| a_l_ecran(nom, p)).map_or(AILLEURS, |(p, echelle)| {
        let _ = f.set_size(tauri::PhysicalSize::new((TAILLE * echelle) as u32, (TAILLE * echelle) as u32));
        let demi = TAILLE * echelle / 2.0;
        PhysicalPosition::new((f64::from(p.x) - demi) as i32, (f64::from(p.y) - demi) as i32)
    });
    let _ = f.set_position(position);
}

/// Met devant les autres la fenêtre qui montre la conception `nom`.
pub fn devant(nom: &str) {
    for _ in 0..10 {
        if let Some(f) = trouver(nom) {
            // SAFETY: simple demande à Windows, sans effet si la fenêtre n'existe plus.
            let _ = unsafe { SetForegroundWindow(f) };
            return;
        }
        std::thread::sleep(Duration::from_millis(100)); // le titre suit le changement d'onglet
    }
}

fn a_l_ecran(nom: &str, [x, y]: [f64; 2]) -> Option<(POINT, f64)> {
    let fenetre = trouver(nom)?;
    // SAFETY: `fenetre` vient d'être énumérée ; une fenêtre fermée entre-temps fait échouer l'appel.
    unsafe {
        let echelle = f64::from(GetDpiForWindow(fenetre)) / 96.0;
        let mut p = POINT { x: (x * echelle) as i32, y: (y * echelle) as i32 };
        ClientToScreen(fenetre, &mut p).as_bool().then_some((p, echelle))
    }
}

struct Recherche<'a> {
    nom: &'a str,
    trouvee: Option<HWND>,
}

/// La fenêtre de SolidCraft dont le titre porte le nom de la conception affichée.
fn trouver(nom: &str) -> Option<HWND> {
    unsafe extern "system" fn examiner(h: HWND, donnees: LPARAM) -> BOOL {
        // SAFETY: `donnees` est la `Recherche` de l'appelant, vivante pendant toute l'énumération.
        let r = unsafe { &mut *(donnees.0 as *mut Recherche) };
        let mut titre = [0u16; 256];
        // SAFETY: `h` est fourni par l'énumération et le tampon est à nous.
        let (n, visible) = unsafe { (GetWindowTextW(h, &mut titre), IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool()) };
        let titre = String::from_utf16_lossy(&titre[..n.max(0) as usize]);
        if visible && titre.ends_with("SolidCraft") && titre.contains(r.nom) {
            r.trouvee = Some(h);
            return false.into();
        }
        true.into()
    }
    let mut r = Recherche { nom, trouvee: None };
    // SAFETY: `r` vit plus longtemps que l'énumération, qui est synchrone. Elle rend une erreur
    // quand on l'arrête tôt : c'est le cas normal.
    let _ = unsafe { EnumWindows(Some(examiner), LPARAM(&raw mut r as isize)) };
    r.trouvee
}
