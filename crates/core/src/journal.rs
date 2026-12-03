//! Journal unique `C:\fixit-log.txt` : obligatoire, une ligne par événement, rotation à 10 Mo.
//!
//! Format d'une ligne : `date heure | utilisateur@poste | composant | message` (comme les anciens scripts).
//! Les mots de passe et clés Wi-Fi n'y sont jamais écrits : les actions « sensibles » n'y laissent que le fait
//! qu'elles ont été lancées (voir `moteur`).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Taille au-delà de laquelle le journal passe en `fixit-log.old.txt`.
pub const TAILLE_MAX: u64 = 10 * 1024 * 1024;

#[derive(Debug)]
pub struct ErreurJournal(pub String);

impl std::fmt::Display for ErreurJournal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for ErreurJournal {}

/// Une ligne de journal. Un message sur plusieurs lignes donne plusieurs lignes de journal.
pub fn formater_lignes(horodatage: &str, utilisateur_poste: &str, composant: &str, message: &str) -> Vec<String> {
    message
        .lines()
        .map(|l| l.trim_end())
        .filter(|l| !l.is_empty())
        .map(|l| format!("{horodatage} | {utilisateur_poste} | {composant} | {l}"))
        .collect()
}

#[derive(Clone)]
pub struct Journal {
    chemin: PathBuf,
    ancien: PathBuf,
    utilisateur_poste: String,
    taille_max: u64,
    verrou: Arc<Mutex<()>>,
}

impl Journal {
    /// `chemin` : en production `C:\fixit-log.txt`. L'ancien journal est `fixit-log.old.txt` dans le même dossier.
    pub fn nouveau(chemin: impl Into<PathBuf>, utilisateur: &str, poste: &str) -> Self {
        let chemin: PathBuf = chemin.into();
        let ancien = chemin.with_file_name("fixit-log.old.txt");
        Self { chemin, ancien, utilisateur_poste: format!("{utilisateur}@{poste}"), taille_max: TAILLE_MAX, verrou: Arc::new(Mutex::new(())) }
    }

    pub fn avec_taille_max(mut self, octets: u64) -> Self {
        self.taille_max = octets;
        self
    }

    pub fn chemin(&self) -> &Path {
        &self.chemin
    }

    fn horodatage() -> String {
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
    }

    /// Passe le journal en `.old` s'il dépasse la taille maximale (l'ancien `.old` est remplacé).
    fn tourner_si_besoin(&self) -> Result<(), ErreurJournal> {
        if let Ok(m) = fs::metadata(&self.chemin) {
            if m.len() > self.taille_max {
                let _ = fs::remove_file(&self.ancien);
                fs::rename(&self.chemin, &self.ancien).map_err(|e| ErreurJournal(format!("rotation du journal impossible : {e}")))?;
            }
        }
        Ok(())
    }

    /// Écrit un message (une ligne par ligne du message). Une erreur d'écriture est **remontée** : l'appelant bloque alors les actions.
    pub fn ecrire(&self, composant: &str, message: &str) -> Result<(), ErreurJournal> {
        let _g = self.verrou.lock().unwrap_or_else(|e| e.into_inner());
        self.tourner_si_besoin()?;
        let lignes = formater_lignes(&Self::horodatage(), &self.utilisateur_poste, composant, message);
        if lignes.is_empty() {
            return Ok(());
        }
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.chemin)
            .map_err(|e| ErreurJournal(format!("impossible d'écrire dans {} : {e}", self.chemin.display())))?;
        for l in lignes {
            writeln!(f, "{l}").map_err(|e| ErreurJournal(format!("écriture dans {} : {e}", self.chemin.display())))?;
        }
        Ok(())
    }

    /// Vérifie que le journal est inscriptible (appelé avant toute action : pas d'action sans journal).
    pub fn verifier(&self) -> Result<(), ErreurJournal> {
        self.ecrire("fixit", "Vérification du journal")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_de_ligne() {
        let l = formater_lignes("2026-12-04 10:00:00", "TEST\\u@PC", "moteur", "bonjour");
        assert_eq!(l, vec!["2026-12-04 10:00:00 | TEST\\u@PC | moteur | bonjour"]);
    }

    #[test]
    fn message_multiligne_donne_plusieurs_lignes_sans_lignes_vides() {
        let l = formater_lignes("t", "u@p", "c", "a\n\nb  \n");
        assert_eq!(l.len(), 2);
        assert!(l[1].ends_with("| b"));
    }

    #[test]
    fn ecriture_et_ajout() {
        let d = tempfile::tempdir().unwrap();
        let j = Journal::nouveau(d.path().join("fixit-log.txt"), "u", "p");
        j.ecrire("test", "un").unwrap();
        j.ecrire("test", "deux").unwrap();
        let t = fs::read_to_string(j.chemin()).unwrap();
        assert_eq!(t.lines().count(), 2);
        assert!(t.contains("| u@p | test | un"));
    }

    #[test]
    fn rotation_au_dela_de_la_taille_max() {
        let d = tempfile::tempdir().unwrap();
        let j = Journal::nouveau(d.path().join("fixit-log.txt"), "u", "p").avec_taille_max(100);
        for i in 0..10 {
            j.ecrire("test", &format!("ligne numéro {i} assez longue pour dépasser"))
                .unwrap();
        }
        assert!(d.path().join("fixit-log.old.txt").exists(), "l'ancien journal doit exister");
        assert!(j.chemin().exists());
        // le journal courant ne contient que la fin
        let courant = fs::read_to_string(j.chemin()).unwrap();
        assert!(courant.lines().count() < 10);
    }

    #[test]
    fn echec_d_ecriture_est_remonte() {
        let d = tempfile::tempdir().unwrap();
        // le « fichier » est un dossier : l'ouverture échoue
        let j = Journal::nouveau(d.path(), "u", "p");
        assert!(j.verifier().is_err());
    }
}
