//! Exécution réelle des commandes (processus, PowerShell, nettoyage de dossiers) et version « simulation ».
//!
//! `Executeur` est un trait : le moteur ne sait pas s'il lance vraiment une commande ou s'il la décrit seulement.
//! C'est ce qui permet de tester toutes les actions sans toucher à un vrai poste, et d'offrir un mode simulation (dry-run).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use crate::action::Genre;
use crate::decodage::decouper_lignes;
use crate::systeme::arguments_powershell;

/// Code renvoyé quand l'utilisateur annule.
pub const CODE_ANNULE: i32 = -2;

pub trait Executeur: Send + Sync {
    /// Exécute une commande dont les `{valeurs}` sont déjà résolues. `sortie` reçoit chaque ligne produite.
    /// Renvoie le code de retour (0 = succès).
    fn lancer(&self, genre: &Genre, annule: &AtomicBool, sortie: &mut dyn FnMut(&str)) -> i32;
}

/// Description lisible d'une commande (pour la simulation et le journal).
pub fn decrire_commande(genre: &Genre) -> String {
    match genre {
        Genre::Exe { programme, args, entree } => {
            let mut s = programme.clone();
            for a in args {
                s.push(' ');
                if a.contains(' ') {
                    s.push('"');
                    s.push_str(a);
                    s.push('"');
                } else {
                    s.push_str(a);
                }
            }
            if let Some(e) = entree {
                s.push_str(&format!(" (entrée standard : {})", e.trim().replace('\n', " / ")));
            }
            s
        }
        Genre::PowerShell { script } => {
            let court: String = script.chars().take(400).collect();
            format!("powershell -Command {court}{}", if script.chars().count() > 400 { "…" } else { "" })
        }
        Genre::ViderDossier { chemin, recursif } => format!("vider le dossier {chemin}{}", if *recursif { "" } else { " (fichiers seulement)" }),
        Genre::Lancer { programme, args } => format!("ouvrir {programme} {}", args.join(" ")).trim_end().to_string(),
        Genre::Info { message } => message.clone(),
    }
}

// ------------------------------------------------------------------------------------------ simulation

/// Exécuteur de simulation : décrit sans exécuter.
#[derive(Default)]
pub struct ExecuteurSimulation;

impl Executeur for ExecuteurSimulation {
    fn lancer(&self, genre: &Genre, _annule: &AtomicBool, sortie: &mut dyn FnMut(&str)) -> i32 {
        match genre {
            Genre::Info { message } => sortie(message),
            autre => sortie(&format!("[SIMULATION] {}", decrire_commande(autre))),
        }
        0
    }
}

// ------------------------------------------------------------------------------------------ sécurité des chemins

/// Poids d'une variable dans un chemin à vider : nombre de dossiers qu'elle représente une fois résolue.
fn poids_variable(nom: &str) -> usize {
    match nom {
        "systemroot" | "programdata" => 2,
        "appdata" | "localappdata" => 5,
        _ => 1,
    }
}

/// Un chemin à vider doit être assez profond (jamais un lecteur ni `C:\Windows` entier) et sans `..`.
/// Le chemin peut contenir des `{variables}` non résolues : chacune compte selon sa profondeur habituelle.
pub fn chemin_de_vidage_sur(chemin: &str) -> bool {
    if chemin.contains("..") {
        return false;
    }
    let mut profondeur = 0;
    for composant in chemin.split('\\').filter(|c| !c.is_empty()) {
        if composant.starts_with('{') && composant.ends_with('}') {
            profondeur += poids_variable(&composant[1..composant.len() - 1]);
        } else if composant.ends_with(':') && composant.len() == 2 {
            profondeur += 1;
        } else if composant == "*" {
            continue;
        } else {
            profondeur += 1;
        }
    }
    profondeur >= 3
}

/// Développe les `*` (un segment entier) en parcourant les dossiers existants.
pub fn developper_jokers(chemin: &str) -> Vec<PathBuf> {
    let segments: Vec<&str> = chemin.split('\\').collect();
    let mut bases: Vec<PathBuf> = vec![PathBuf::new()];
    for (i, seg) in segments.iter().enumerate() {
        let mut suivantes = Vec::new();
        for b in &bases {
            let b = if i == 1 && b.as_os_str().to_string_lossy().ends_with(':') { PathBuf::from(format!("{}\\", b.display())) } else { b.clone() };
            if *seg == "*" {
                if let Ok(rd) = std::fs::read_dir(&b) {
                    for e in rd.flatten() {
                        if e.file_type().map(|t| t.is_dir() && !t.is_symlink()).unwrap_or(false) {
                            suivantes.push(e.path());
                        }
                    }
                }
            } else {
                suivantes.push(b.join(seg));
            }
        }
        bases = suivantes;
    }
    bases
}

/// Vide un dossier en gardant le dossier. Renvoie (éléments supprimés, éléments ignorés : en cours d'utilisation, droits…).
/// Les liens symboliques ne sont jamais suivis.
pub fn vider_dossier(dossier: &Path, recursif: bool) -> (usize, usize) {
    let (mut ok, mut ko) = (0, 0);
    let Ok(rd) = std::fs::read_dir(dossier) else { return (0, 0) };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
        let res = if meta.is_dir() && !meta.file_type().is_symlink() {
            if recursif { std::fs::remove_dir_all(&p) } else { continue }
        } else if meta.file_type().is_symlink() {
            continue;
        } else {
            std::fs::remove_file(&p)
        };
        if res.is_ok() {
            ok += 1;
        } else {
            ko += 1;
        }
    }
    (ok, ko)
}

// ------------------------------------------------------------------------------------------ exécution réelle

#[derive(Default)]
pub struct ExecuteurReel;

#[cfg(windows)]
fn sans_fenetre(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
}
#[cfg(not(windows))]
fn sans_fenetre(_c: &mut Command) {}

/// Ligne passée telle quelle à `cmd` pour ouvrir un programme : `/C start "" programme args…`.
/// Elle est écrite à la main parce que `cmd` ne suit pas les règles de guillemets de `Command::args`
/// (qui transformait le titre vide `""` en `"\"\""` : Windows cherchait alors un programme nommé `\\`).
/// Un élément contenant une espace ou un caractère spécial de `cmd` est mis entre guillemets ;
/// un guillemet dans un élément est refusé (`None`).
pub fn ligne_cmd_lancer(programme: &str, args: &[String]) -> Option<String> {
    let mut ligne = String::from("/C start \"\"");
    for element in std::iter::once(programme).chain(args.iter().map(String::as_str)) {
        if element.contains('"') {
            return None;
        }
        ligne.push(' ');
        if element.is_empty() || element.chars().any(|c| c.is_whitespace() || "&|<>^()".contains(c)) {
            ligne.push('"');
            ligne.push_str(element);
            ligne.push('"');
        } else {
            ligne.push_str(element);
        }
    }
    Some(ligne)
}

#[cfg(windows)]
fn ligne_brute(c: &mut Command, ligne: &str) {
    use std::os::windows::process::CommandExt;
    c.raw_arg(ligne);
}
#[cfg(not(windows))]
fn ligne_brute(c: &mut Command, ligne: &str) {
    c.args(ligne.split(' '));
}

fn lancer_processus(programme: &str, args: &[String], entree: Option<&str>, annule: &AtomicBool, sortie: &mut dyn FnMut(&str)) -> i32 {
    let mut c = Command::new(programme);
    c.args(args).stdin(if entree.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    sans_fenetre(&mut c);
    let mut enfant = match c.spawn() {
        Ok(e) => e,
        Err(e) => {
            sortie(&format!("Impossible de lancer {programme} : {e}"));
            return 127;
        }
    };
    if let (Some(texte), Some(mut stdin)) = (entree, enfant.stdin.take()) {
        let _ = stdin.write_all(texte.as_bytes());
        // le flux est fermé en sortant de la portée : le programme voit la fin de l'entrée
    }
    let (tx, rx) = mpsc::channel::<Vec<String>>();
    let mut lecteurs = Vec::new();
    for flux in [enfant.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>), enfant.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>)].into_iter().flatten() {
        let tx = tx.clone();
        lecteurs.push(std::thread::spawn(move || {
            let mut flux = flux;
            let mut tampon: Vec<u8> = Vec::new();
            let mut bloc = [0u8; 4096];
            loop {
                match flux.read(&mut bloc) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        tampon.extend_from_slice(&bloc[..n]);
                        let l = decouper_lignes(&mut tampon, false);
                        if !l.is_empty() && tx.send(l).is_err() {
                            return;
                        }
                    }
                }
            }
            let l = decouper_lignes(&mut tampon, true);
            if !l.is_empty() {
                let _ = tx.send(l);
            }
        }));
    }
    drop(tx);
    let mut annule_demande = false;
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(lignes) => {
                for l in lignes {
                    sortie(&l);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        if annule.load(Ordering::Relaxed) && !annule_demande {
            annule_demande = true;
            let _ = enfant.kill();
            sortie("Annulé par l'utilisateur : commande arrêtée.");
        }
    }
    for l in lecteurs {
        let _ = l.join();
    }
    let code = enfant.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
    if annule_demande { CODE_ANNULE } else { code }
}

impl Executeur for ExecuteurReel {
    fn lancer(&self, genre: &Genre, annule: &AtomicBool, sortie: &mut dyn FnMut(&str)) -> i32 {
        match genre {
            Genre::Exe { programme, args, entree } => lancer_processus(programme, args, entree.as_deref(), annule, sortie),
            Genre::PowerShell { script } => lancer_processus("powershell", &arguments_powershell(script), None, annule, sortie),
            Genre::ViderDossier { chemin, recursif } => {
                if !chemin_de_vidage_sur(chemin) {
                    sortie(&format!("Refusé : chemin trop court ou dangereux ({chemin})."));
                    return 1;
                }
                let (mut total_ok, mut total_ko) = (0, 0);
                for d in developper_jokers(chemin) {
                    if annule.load(Ordering::Relaxed) {
                        return CODE_ANNULE;
                    }
                    if d.is_dir() {
                        let (ok, ko) = vider_dossier(&d, *recursif);
                        total_ok += ok;
                        total_ko += ko;
                    }
                }
                sortie(&format!("{total_ok} élément(s) supprimé(s), {total_ko} ignoré(s) (fichiers en cours d'utilisation ou protégés)."));
                0
            }
            Genre::Lancer { programme, args } => {
                let Some(ligne) = ligne_cmd_lancer(programme, args) else {
                    sortie(&format!("Refusé : guillemet dans la commande à ouvrir ({programme})."));
                    return 1;
                };
                let mut c = Command::new("cmd");
                ligne_brute(&mut c, &ligne);
                c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                sans_fenetre(&mut c);
                match c.spawn() {
                    Ok(mut e) => {
                        // `start` rend la main aussitôt ; si le programme est introuvable, Windows peut afficher une
                        // boîte de dialogue que personne ne ferme (session sans bureau) : on n'attend pas plus de 15 s.
                        let debut = std::time::Instant::now();
                        let code = loop {
                            match e.try_wait() {
                                Ok(Some(s)) => break s.code().unwrap_or(-1),
                                Ok(None) if debut.elapsed() < std::time::Duration::from_secs(15) => std::thread::sleep(std::time::Duration::from_millis(100)),
                                _ => {
                                    let _ = e.kill();
                                    sortie(&format!("{programme} n'a pas répondu en 15 s (programme introuvable ou boîte de dialogue en attente)."));
                                    break -1;
                                }
                            }
                        };
                        if code != 0 {
                            sortie(&format!("{programme} n'a pas pu être ouvert (code {code})."));
                        } else {
                            sortie(&format!("{programme} ouvert."));
                        }
                        code
                    }
                    Err(e) => {
                        sortie(&format!("Impossible d'ouvrir {programme} : {e}"));
                        1
                    }
                }
            }
            Genre::Info { message } => {
                sortie(message);
                0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_ligne_d_ouverture_garde_un_titre_vide_lisible_par_cmd() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(ligne_cmd_lancer("chrome", &a(&["--disable-extensions"])).unwrap(), r#"/C start "" chrome --disable-extensions"#);
        assert_eq!(ligne_cmd_lancer("cleanmgr", &[]).unwrap(), r#"/C start "" cleanmgr"#);
        assert_eq!(ligne_cmd_lancer("control.exe", &a(&["/name", "Microsoft.Troubleshooting"])).unwrap(), r#"/C start "" control.exe /name Microsoft.Troubleshooting"#);
        assert_eq!(ligne_cmd_lancer(r"C:\Program Files\x.exe", &a(&["a&b"])).unwrap(), r#"/C start "" "C:\Program Files\x.exe" "a&b""#);
        assert!(ligne_cmd_lancer("x", &a(&["\"y"])).is_none());
        assert!(!ligne_cmd_lancer("chrome", &[]).unwrap().contains('\\'));
    }

    #[test]
    fn toutes_les_ouvertures_du_catalogue_ont_une_ligne_valide() {
        for action in crate::catalogue::actions_sans_preregalages() {
            for c in &action.commandes {
                if let Genre::Lancer { programme, args } = &c.genre {
                    assert!(ligne_cmd_lancer(programme, args).is_some(), "{} : {programme}", action.id);
                }
            }
        }
    }

    #[test]
    fn simulation_n_execute_rien() {
        let g = Genre::Exe { programme: "sfc".into(), args: vec!["/scannow".into()], entree: None };
        let mut sortie = vec![];
        let code = ExecuteurSimulation.lancer(&g, &AtomicBool::new(false), &mut |l| sortie.push(l.to_string()));
        assert_eq!(code, 0);
        assert_eq!(sortie, vec!["[SIMULATION] sfc /scannow"]);
    }

    #[test]
    fn description_des_arguments_avec_espaces() {
        let g = Genre::Exe { programme: "netsh".into(), args: vec!["set".into(), "Ethernet 2".into()], entree: Some("a\nb\n".into()) };
        assert_eq!(decrire_commande(&g), "netsh set \"Ethernet 2\" (entrée standard : a / b)");
    }

    #[test]
    fn chemins_de_vidage() {
        assert!(chemin_de_vidage_sur("{systemroot}\\Temp"));
        assert!(chemin_de_vidage_sur("{systemdrive}\\Users\\*\\AppData\\Local\\Temp"));
        assert!(chemin_de_vidage_sur("C:\\Windows\\Temp"));
        assert!(chemin_de_vidage_sur("{appdata}\\Microsoft\\Windows\\Recent"));
        assert!(!chemin_de_vidage_sur("C:\\"));
        assert!(!chemin_de_vidage_sur("C:\\Windows"));
        assert!(!chemin_de_vidage_sur("{systemroot}"));
        assert!(!chemin_de_vidage_sur("{systemdrive}\\Users"));
        assert!(!chemin_de_vidage_sur("C:\\Windows\\Temp\\..\\System32"));
    }

    #[test]
    fn vidage_garde_le_dossier_et_respecte_le_mode_recursif() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a.tmp"), "x").unwrap();
        std::fs::create_dir(d.path().join("sous")).unwrap();
        std::fs::write(d.path().join("sous").join("b.tmp"), "x").unwrap();
        let (ok, ko) = vider_dossier(d.path(), false);
        assert_eq!((ok, ko), (1, 0));
        assert!(d.path().join("sous").join("b.tmp").exists(), "mode non récursif : sous-dossier conservé");
        let (ok, _) = vider_dossier(d.path(), true);
        assert_eq!(ok, 1);
        assert!(d.path().exists(), "le dossier lui-même est conservé");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0);
    }

    #[test]
    fn jokers_developpes_sur_les_dossiers_existants() {
        let d = tempfile::tempdir().unwrap();
        for u in ["alice", "bob"] {
            std::fs::create_dir_all(d.path().join("Users").join(u).join("Temp")).unwrap();
        }
        std::fs::write(d.path().join("Users").join("fichier.txt"), "x").unwrap();
        let motif = format!("{}\\Users\\*\\Temp", d.path().display());
        let mut trouves = developper_jokers(&motif);
        trouves.sort();
        assert_eq!(trouves.len(), 2, "{trouves:?}");
        assert!(trouves.iter().all(|p| p.ends_with("Temp")));
    }

    #[test]
    fn refus_d_un_chemin_dangereux_par_l_executeur_reel() {
        let g = Genre::ViderDossier { chemin: "C:\\Windows".into(), recursif: true };
        let mut sortie = vec![];
        let code = ExecuteurReel.lancer(&g, &AtomicBool::new(false), &mut |l| sortie.push(l.to_string()));
        assert_eq!(code, 1);
        assert!(sortie[0].contains("Refusé"));
    }
}
