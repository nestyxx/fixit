//! Accès en **lecture** au système, derrière un trait pour pouvoir le remplacer par des données simulées.
//!
//! Tout ce qui sert à décider (version de Windows, poste géré, pilote présent, VBS active…) passe par `Systeme`.
//! Les actions qui *modifient* le système passent, elles, par `executeur::Executeur`.

use std::collections::HashSet;
use std::process::{Command, Stdio};
use std::sync::Mutex;

use crate::decodage::decoder_ligne;

/// Résultat d'une commande de lecture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sortie {
    pub code: i32,
    pub texte: String,
}

impl Sortie {
    pub fn ok(texte: &str) -> Self {
        Self { code: 0, texte: texte.to_string() }
    }
    pub fn echec(code: i32, texte: &str) -> Self {
        Self { code, texte: texte.to_string() }
    }
}

/// Préfixe commun des scripts PowerShell : sortie en UTF-8 (sinon les accents sont perdus), pas de barre de progression.
pub const PREAMBULE_POWERSHELL: &str = "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Continue'; ";

/// Arguments pour lancer un script PowerShell sans profil ni interaction.
pub fn arguments_powershell(script: &str) -> Vec<String> {
    vec![
        "-NoProfile".into(),
        "-NonInteractive".into(),
        "-ExecutionPolicy".into(),
        "Bypass".into(),
        "-Command".into(),
        format!("{PREAMBULE_POWERSHELL}{script}"),
    ]
}

/// Lecture du système. Toutes les méthodes sont sans effet de bord.
pub trait Systeme: Send + Sync {
    /// Lance une commande de lecture et capture sa sortie.
    fn lire(&self, programme: &str, args: &[String]) -> Sortie;
    /// Le fichier ou dossier existe-t-il ?
    fn existe(&self, chemin: &str) -> bool;
    /// `utilisateur@poste` pour le journal.
    fn identite(&self) -> (String, String);
    /// Le processus a-t-il les droits administrateur ?
    fn est_administrateur(&self) -> bool;
    /// Variable d'environnement.
    fn variable(&self, nom: &str) -> Option<String>;

    /// Raccourci : script PowerShell en lecture seule.
    fn powershell(&self, script: &str) -> Sortie {
        self.lire("powershell", &arguments_powershell(script))
    }
}

/// Implémentation réelle (Windows).
#[derive(Default)]
pub struct SystemeReel;

#[cfg(windows)]
fn sans_fenetre(c: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}
#[cfg(not(windows))]
fn sans_fenetre(c: &mut Command) -> &mut Command {
    c
}

impl Systeme for SystemeReel {
    fn lire(&self, programme: &str, args: &[String]) -> Sortie {
        let mut c = Command::new(programme);
        c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        sans_fenetre(&mut c);
        match c.output() {
            Ok(o) => {
                let mut texte = String::new();
                for flux in [&o.stdout, &o.stderr] {
                    for l in flux.split(|b| *b == b'\n') {
                        let l = decoder_ligne(l);
                        if !l.trim().is_empty() {
                            texte.push_str(l.trim_end());
                            texte.push('\n');
                        }
                    }
                }
                Sortie { code: o.status.code().unwrap_or(-1), texte }
            }
            Err(e) => Sortie { code: -1, texte: format!("impossible de lancer {programme} : {e}") },
        }
    }

    fn existe(&self, chemin: &str) -> bool {
        std::path::Path::new(chemin).exists()
    }

    fn identite(&self) -> (String, String) {
        let domaine = std::env::var("USERDOMAIN").unwrap_or_default();
        let user = std::env::var("USERNAME").unwrap_or_else(|_| "inconnu".into());
        let poste = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "poste".into());
        let utilisateur = if domaine.is_empty() { user } else { format!("{domaine}\\{user}") };
        (utilisateur, poste)
    }

    fn est_administrateur(&self) -> bool {
        // `net session` n'aboutit que pour un administrateur : même test que les anciens scripts.
        self.lire("net", &["session".into()]).code == 0
    }

    fn variable(&self, nom: &str) -> Option<String> {
        std::env::var(nom).ok()
    }
}

/// Système simulé pour les tests et la démonstration : réponses prédéfinies selon un fragment de la ligne de commande.
#[derive(Default)]
pub struct SystemeSimule {
    reponses: Vec<(String, Sortie)>,
    fichiers: HashSet<String>,
    pub administrateur: bool,
    variables: Vec<(String, String)>,
    pub appels: Mutex<Vec<String>>,
}

impl SystemeSimule {
    pub fn new() -> Self {
        Self { administrateur: true, ..Default::default() }
    }
    /// Quand la ligne de commande contient `fragment`, renvoie `sortie` (première correspondance gagnante).
    pub fn repond(mut self, fragment: &str, sortie: Sortie) -> Self {
        self.reponses.push((fragment.to_string(), sortie));
        self
    }
    pub fn avec_fichier(mut self, chemin: &str) -> Self {
        self.fichiers.insert(chemin.to_lowercase());
        self
    }
    pub fn avec_variable(mut self, nom: &str, valeur: &str) -> Self {
        self.variables.push((nom.to_string(), valeur.to_string()));
        self
    }
    pub fn sans_administrateur(mut self) -> Self {
        self.administrateur = false;
        self
    }
}

impl Systeme for SystemeSimule {
    fn lire(&self, programme: &str, args: &[String]) -> Sortie {
        let ligne = format!("{programme} {}", args.join(" "));
        self.appels.lock().unwrap().push(ligne.clone());
        for (fragment, sortie) in &self.reponses {
            if ligne.contains(fragment.as_str()) {
                return sortie.clone();
            }
        }
        Sortie::echec(1, "commande non simulée")
    }
    fn existe(&self, chemin: &str) -> bool {
        self.fichiers.contains(&chemin.to_lowercase())
    }
    fn identite(&self) -> (String, String) {
        ("TEST\\technicien".into(), "POSTE-TEST".into())
    }
    fn est_administrateur(&self) -> bool {
        self.administrateur
    }
    fn variable(&self, nom: &str) -> Option<String> {
        self.variables.iter().find(|(n, _)| n.eq_ignore_ascii_case(nom)).map(|(_, v)| v.clone())
    }
}

/// Dossier des données de l'application (`%ProgramData%\Fixit`).
pub fn dossier_donnees(systeme: &dyn Systeme) -> String {
    let base = systeme.variable("ProgramData").unwrap_or_else(|| "C:\\ProgramData".into());
    format!("{}\\Fixit", base.trim_end_matches('\\'))
}

/// Emplacement permanent de l'exécutable, vers lequel les tâches planifiées pointent.
pub fn exe_permanent(systeme: &dyn Systeme) -> String {
    format!("{}\\Fixit.exe", dossier_donnees(systeme))
}

/// Lecteur système (`C:`).
pub fn lecteur_systeme(systeme: &dyn Systeme) -> String {
    systeme.variable("SystemDrive").unwrap_or_else(|| "C:".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simule_repond_selon_fragment() {
        let s = SystemeSimule::new().repond("Get-Date", Sortie::ok("2026"));
        assert_eq!(s.powershell("Get-Date").texte, "2026");
        assert_eq!(s.powershell("autre").code, 1);
    }

    #[test]
    fn chemins_de_donnees() {
        let s = SystemeSimule::new().avec_variable("ProgramData", "D:\\PD\\");
        assert_eq!(dossier_donnees(&s), "D:\\PD\\Fixit");
        assert_eq!(exe_permanent(&s), "D:\\PD\\Fixit\\Fixit.exe");
    }

    #[test]
    fn existe_ignore_la_casse() {
        let s = SystemeSimule::new().avec_fichier("C:\\Windows\\X.sys");
        assert!(s.existe("c:\\windows\\x.SYS"));
    }
}
