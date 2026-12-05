//! Coque Tauri de Fixit : expose le cœur (`fixit-core`) à l'interface et fournit le mode ligne de commande.
//!
//! Toute la logique est dans `fixit-core` (testée sans Windows). Ici, seulement le branchement : état partagé,
//! commandes appelables depuis l'interface, émission des événements d'exécution et console du mode CLI.

use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use fixit_core::action::Action;
use fixit_core::catalogue;
use fixit_core::cli;
use fixit_core::codes;
use fixit_core::diagnostic as etat_poste;
use fixit_core::diagnostic::ResultatRubrique;
use fixit_core::executeur::ExecuteurReel;
use fixit_core::historique::{Execution, Historique};
use fixit_core::journal::Journal;
use fixit_core::moteur::{Demande, Evenement, Moteur, Resultat};
use fixit_core::problemes::{self, Constat, Fiche};
use fixit_core::secours;
use fixit_core::systeme::{dossier_donnees, exe_permanent, Systeme, SystemeReel};
use serde::Serialize;
use tauri::{Emitter, Manager, State};

/// Fichier journal unique, à la racine du disque système (cahier des charges).
const CHEMIN_JOURNAL: &str = "C:\\fixit-log.txt";
/// Journal des anciens scripts : signalé dans l'historique, jamais supprimé.
const ANCIEN_JOURNAL: &str = "C:\\@Arobase-Fixit.log";
const EVENEMENT: &str = "fixit://evenement";

fn construire_moteur() -> Arc<Moteur> {
    let systeme = Arc::new(SystemeReel);
    let (utilisateur, poste) = systeme.identite();
    let journal = Arc::new(Journal::nouveau(CHEMIN_JOURNAL, &utilisateur, &poste));
    let historique = Arc::new(Historique::nouveau(format!("{}\\historique.jsonl", dossier_donnees(systeme.as_ref()))));
    Arc::new(Moteur::new(systeme, Arc::new(ExecuteurReel), journal, historique))
}

struct Etat {
    moteur: Arc<Moteur>,
    en_cours: Mutex<bool>,
    annule: Arc<AtomicBool>,
}

#[derive(Serialize)]
struct Infos {
    version: &'static str,
    windows: Option<fixit_core::versions::InfoWindows>,
    verdict: fixit_core::versions::Verdict,
    /// Le mode atelier peut-il lever le refus de version de ce poste ?
    atelier_possible: bool,
    utilisateur: String,
    poste: String,
    exe_actuel: String,
    exe_permanent: String,
    copie_permanente: bool,
    est_copie_permanente: bool,
    journal: String,
    ancien_journal: bool,
}

#[tauri::command]
fn infos(etat: State<Etat>) -> Infos {
    let m = &etat.moteur;
    let (windows, verdict) = m.verdict_os();
    let (utilisateur, poste) = m.systeme.identite();
    let actuel = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
    let permanent = exe_permanent(m.systeme.as_ref());
    Infos {
        version: fixit_core::VERSION,
        windows,
        verdict,
        atelier_possible: m.atelier_possible(),
        utilisateur,
        poste,
        est_copie_permanente: actuel.eq_ignore_ascii_case(&permanent),
        exe_actuel: actuel,
        copie_permanente: m.systeme.existe(&permanent),
        exe_permanent: permanent,
        journal: m.journal.chemin().display().to_string(),
        ancien_journal: Path::new(ANCIEN_JOURNAL).exists(),
    }
}

#[tauri::command]
fn lister_actions() -> Vec<Action> {
    catalogue::toutes_les_actions()
}

#[tauri::command]
async fn executer_action(app: tauri::AppHandle, etat: State<'_, Etat>, demande: Demande) -> Result<Resultat, String> {
    {
        let mut en_cours = etat.en_cours.lock().unwrap();
        if *en_cours {
            return Err("Une action est déjà en cours.".into());
        }
        *en_cours = true;
    }
    etat.annule.store(false, Ordering::SeqCst);
    let moteur = etat.moteur.clone();
    let annule = etat.annule.clone();
    let resultat = tauri::async_runtime::spawn_blocking(move || {
        moteur.executer(&demande, &annule, &mut |e: Evenement| {
            let _ = app.emit(EVENEMENT, e);
        })
    })
    .await;
    *etat.en_cours.lock().unwrap() = false;
    resultat.map_err(|e| format!("L'exécution a échoué : {e}"))
}

#[tauri::command]
fn annuler(etat: State<Etat>) {
    let _ = etat.moteur.journal.ecrire("interface", "Annulation demandée par l'utilisateur");
    etat.annule.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn historique_lister(etat: State<Etat>, limite: Option<usize>) -> Vec<Execution> {
    etat.moteur.historique.lister(limite.unwrap_or(500))
}

#[tauri::command]
fn historique_detail(etat: State<Etat>, id: u64) -> Option<Execution> {
    etat.moteur.historique.detail(id)
}

#[tauri::command]
fn journal_ouvrir(app: tauri::AppHandle, etat: State<Etat>, ancien: bool) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let chemin = if ancien { ANCIEN_JOURNAL.to_string() } else { etat.moteur.journal.chemin().display().to_string() };
    if !Path::new(&chemin).exists() {
        return Err(format!("Le fichier {chemin} n'existe pas encore."));
    }
    app.opener().open_path(chemin, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn problemes_lister() -> Vec<Fiche> {
    problemes::charger()
}

/// D'où viennent les fiches : intégrées, pack externe valide ou pack refusé (avec la raison, aussi écrite au journal).
#[tauri::command]
fn problemes_origine(etat: State<Etat>) -> problemes::OrigineFiches {
    let (_, origine) = problemes::charger_avec_origine();
    let message = match &origine {
        problemes::OrigineFiches::Embarquees => None,
        problemes::OrigineFiches::Externe { chemin, nombre } => Some(format!("Pack de fiches externe utilisé : {chemin} ({nombre} fiches)")),
        problemes::OrigineFiches::Refusee { chemin, raison } => Some(format!("ATTENTION pack de fiches externe refusé ({chemin}) : {raison} ; fiches intégrées utilisées")),
    };
    if let Some(m) = message {
        let _ = etat.moteur.journal.ecrire("problemes", &m);
    }
    origine
}

#[derive(Serialize)]
struct Analyse {
    constats: Vec<Constat>,
    rapport: String,
}

#[tauri::command]
async fn problemes_analyser(etat: State<'_, Etat>) -> Result<Analyse, String> {
    let moteur = etat.moteur.clone();
    let _ = moteur.journal.ecrire("problemes", "Analyse de tous les problèmes connus (lecture seule)");
    tauri::async_runtime::spawn_blocking(move || {
        let constats = problemes::detecter_tout(moteur.systeme.as_ref());
        let rapport = problemes::formater_rapport(&problemes::charger(), &constats);
        Analyse { constats, rapport }
    })
    .await
    .map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct Diagnostic {
    rubriques: Vec<ResultatRubrique>,
    texte: String,
}

#[tauri::command]
async fn diagnostiquer(etat: State<'_, Etat>) -> Result<Diagnostic, String> {
    let moteur = etat.moteur.clone();
    let _ = moteur.journal.ecrire("diagnostic", "Diagnostic du poste (lecture seule)");
    tauri::async_runtime::spawn_blocking(move || {
        let rubriques = etat_poste::executer(moteur.systeme.as_ref());
        let (u, p) = moteur.systeme.identite();
        let texte = etat_poste::formater(&rubriques, &p, &u, &chrono::Local::now().format("%Y-%m-%d %H:%M").to_string());
        Diagnostic { rubriques, texte }
    })
    .await
    .map_err(|e| e.to_string())
}

/// Contenu d'un script de secours (l'interface propose ensuite « Enregistrer sous… »).
#[tauri::command]
fn script_secours(id: String) -> Result<serde_json::Value, String> {
    let s = secours::generer(&id).ok_or_else(|| format!("Script inconnu : {id}"))?;
    Ok(serde_json::json!({ "nom_fichier": s.nom_fichier, "contenu": s.contenu }))
}

/// Enregistre un texte choisi par l'utilisateur (rapport de diagnostic, script de secours). Seules les extensions
/// `.txt` et `.cmd` sont acceptées : cette commande ne doit pas pouvoir créer un exécutable.
#[tauri::command]
fn enregistrer_texte(etat: State<Etat>, chemin: String, contenu: String) -> Result<(), String> {
    let ext = Path::new(&chemin).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if ext != "txt" && ext != "cmd" {
        return Err("Seuls les fichiers .txt et .cmd peuvent être enregistrés.".into());
    }
    std::fs::write(&chemin, contenu.as_bytes()).map_err(|e| format!("Écriture impossible : {e}"))?;
    let _ = etat.moteur.journal.ecrire("interface", &format!("Fichier enregistré : {chemin}"));
    Ok(())
}

/// Copie Fixit vers `C:\ProgramData\Fixit` : les tâches planifiées pointeront vers cette copie, pas vers le dossier
/// où l'exécutable a été téléchargé. Action explicite de l'utilisateur, journalisée.
#[tauri::command]
fn copier_vers_programdata(etat: State<Etat>) -> Result<String, String> {
    let m = &etat.moteur;
    let source = std::env::current_exe().map_err(|e| e.to_string())?;
    let cible = std::path::PathBuf::from(exe_permanent(m.systeme.as_ref()));
    if source.to_string_lossy().eq_ignore_ascii_case(&cible.to_string_lossy()) {
        return Ok(cible.display().to_string());
    }
    m.journal.verifier().map_err(|e| e.0)?;
    let _ = m.journal.ecrire("interface", &format!("Copie de Fixit vers {}", cible.display()));
    if let Some(dossier) = cible.parent() {
        std::fs::create_dir_all(dossier).map_err(|e| format!("Création du dossier impossible : {e}"))?;
    }
    std::fs::copy(&source, &cible).map_err(|e| format!("Copie impossible : {e}"))?;
    Ok(cible.display().to_string())
}

pub fn run() {
    let etat = Etat { moteur: construire_moteur(), en_cours: Mutex::new(false), annule: Arc::new(AtomicBool::new(false)) };
    etat.moteur.journaliser_demarrage("interface graphique");
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(etat)
        .invoke_handler(tauri::generate_handler![
            infos,
            lister_actions,
            executer_action,
            annuler,
            historique_lister,
            historique_detail,
            journal_ouvrir,
            problemes_lister,
            problemes_origine,
            problemes_analyser,
            diagnostiquer,
            script_secours,
            enregistrer_texte,
            copier_vers_programdata
        ])
        .on_window_event(|fenetre, evenement| {
            if let tauri::WindowEvent::Destroyed = evenement
                && let Some(etat) = fenetre.app_handle().try_state::<Etat>() {
                    etat.moteur.journaliser_fin(codes::OK);
                }
        })
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Fixit");
}

// --- Mode ligne de commande -------------------------------------------------------------------------------------

#[cfg(windows)]
mod console {
    use std::fs::OpenOptions;
    use std::io::{BufRead, BufReader, Write};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(pid: u32) -> i32;
        fn GetStdHandle(n: u32) -> isize;
        fn SetConsoleOutputCP(cp: u32) -> i32;
    }

    fn valide(h: isize) -> bool {
        h != 0 && h != -1
    }

    /// L'exécutable n'a pas de console propre (sous-système Windows) : on rattache celle de l'invite de commandes qui
    /// l'a lancé. Si la sortie est redirigée (fichier, tube), les poignées héritées sont déjà valides et servent telles quelles.
    pub fn ouvrir() -> (Box<dyn Write>, Box<dyn BufRead>) {
        unsafe {
            AttachConsole(0xFFFF_FFFF);
            SetConsoleOutputCP(65001);
            let sortie: Box<dyn Write> = if valide(GetStdHandle(0xFFFF_FFF5)) {
                Box::new(std::io::stdout())
            } else {
                match OpenOptions::new().write(true).open("CONOUT$") {
                    Ok(f) => Box::new(f),
                    Err(_) => Box::new(std::io::sink()),
                }
            };
            let entree: Box<dyn BufRead> = if valide(GetStdHandle(0xFFFF_FFF6)) {
                Box::new(BufReader::new(std::io::stdin()))
            } else {
                match OpenOptions::new().read(true).open("CONIN$") {
                    Ok(f) => Box::new(BufReader::new(f)),
                    Err(_) => Box::new(std::io::empty()),
                }
            };
            (sortie, entree)
        }
    }
}

#[cfg(not(windows))]
mod console {
    use std::io::{BufRead, Write};
    pub fn ouvrir() -> (Box<dyn Write>, Box<dyn BufRead>) {
        (Box::new(std::io::stdout()), Box::new(std::io::BufReader::new(std::io::stdin())))
    }
}

/// Exécute le mode ligne de commande et renvoie le code de retour du programme.
pub fn executer_console(args: &[String]) -> i32 {
    let (mut sortie, mut entree) = console::ouvrir();
    let options = match cli::analyser(args) {
        Ok(o) => o,
        Err(e) => {
            if args.iter().any(|a| a.eq_ignore_ascii_case("--json")) {
                let _ = writeln!(sortie, "{}", fixit_core::contrat::erreur(&e, codes::OPTION_INVALIDE));
            } else {
                let _ = writeln!(sortie, "{e}\nUtilisez --aide pour la liste des options.");
            }
            return codes::OPTION_INVALIDE;
        }
    };
    let moteur = construire_moteur();
    let agit = !options.aide && !options.version;
    if agit {
        moteur.journaliser_demarrage(&args.join(" "));
        if let Some(o) = &options.origine {
            let _ = moteur.journal.ecrire("fixit", &format!("Origine de la demande : {o}"));
        }
    }
    let annule = AtomicBool::new(false);
    let sortie = Mutex::new(sortie);
    let code = cli::lancer(
        &moteur,
        &options,
        &annule,
        &mut |l| {
            let _ = writeln!(sortie.lock().unwrap(), "{l}");
        },
        &mut |question| {
            let mut s = sortie.lock().unwrap();
            let _ = write!(s, "{question}\nConfirmer (O/N) ? ");
            let _ = s.flush();
            let mut reponse = String::new();
            let _ = entree.read_line(&mut reponse);
            matches!(reponse.trim().to_lowercase().as_str(), "o" | "oui" | "y" | "yes")
        },
    );
    if agit {
        moteur.journaliser_fin(code);
    }
    code
}
