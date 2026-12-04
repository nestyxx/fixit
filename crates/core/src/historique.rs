//! Historique structuré des exécutions (une ligne JSON par exécution dans `%ProgramData%\Fixit\historique.jsonl`).
//! `C:\fixit-log.txt` reste la référence ; l'historique sert l'écran « Historique » de l'application.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

/// Sortie conservée par exécution : la fin, au-delà on tronque (le journal garde tout).
const SORTIE_MAX: usize = 200_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Statut {
    Reussi,
    Echec,
    Annule,
    Refuse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Execution {
    pub id: u64,
    /// Secondes depuis 1970 (UTC).
    pub debut: i64,
    pub action_id: String,
    pub libelle: String,
    pub statut: Statut,
    pub code: i32,
    pub duree_ms: u64,
    pub simulation: bool,
    pub utilisateur: String,
    pub version_fixit: String,
    pub sortie: String,
}

impl Execution {
    /// Tronque la sortie à ses derniers caractères.
    pub fn tronquer(&mut self) {
        let n = self.sortie.chars().count();
        if n > SORTIE_MAX {
            let reste: String = self.sortie.chars().skip(n - SORTIE_MAX).collect();
            self.sortie = format!("[… début tronqué, voir le journal]\n{reste}");
        }
    }
}

#[derive(Clone)]
pub struct Historique {
    chemin: PathBuf,
    verrou: Arc<Mutex<()>>,
}

impl Historique {
    pub fn nouveau(chemin: impl Into<PathBuf>) -> Self {
        Self { chemin: chemin.into(), verrou: Arc::new(Mutex::new(())) }
    }

    pub fn chemin(&self) -> &std::path::Path {
        &self.chemin
    }

    fn tout_lire(&self) -> Vec<Execution> {
        let Ok(texte) = fs::read_to_string(&self.chemin) else { return vec![] };
        texte.lines().filter_map(|l| serde_json::from_str::<Execution>(l).ok()).collect()
    }

    /// Ajoute une exécution (attribue son identifiant) et la renvoie.
    pub fn ajouter(&self, mut e: Execution) -> std::io::Result<Execution> {
        let _g = self.verrou.lock().unwrap_or_else(|p| p.into_inner());
        let prochain = self.tout_lire().iter().map(|x| x.id).max().unwrap_or(0) + 1;
        e.id = prochain;
        e.tronquer();
        if let Some(dir) = self.chemin.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut f = OpenOptions::new().create(true).append(true).open(&self.chemin)?;
        writeln!(f, "{}", serde_json::to_string(&e).map_err(std::io::Error::other)?)?;
        Ok(e)
    }

    /// Les exécutions les plus récentes d'abord, sans leur sortie (voir `detail`).
    pub fn lister(&self, limite: usize) -> Vec<Execution> {
        let mut t = self.tout_lire();
        t.sort_by_key(|e| std::cmp::Reverse(e.id));
        t.truncate(limite);
        for e in &mut t {
            e.sortie.clear();
        }
        t
    }

    pub fn detail(&self, id: u64) -> Option<Execution> {
        self.tout_lire().into_iter().find(|e| e.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exec(action: &str, sortie: &str) -> Execution {
        Execution { id: 0, debut: 1_700_000_000, action_id: action.into(), libelle: action.into(), statut: Statut::Reussi, code: 0, duree_ms: 10, simulation: false, utilisateur: "u@p".into(), version_fixit: "2.0.0".into(), sortie: sortie.into() }
    }

    #[test]
    fn ajout_liste_et_detail() {
        let d = tempfile::tempdir().unwrap();
        let h = Historique::nouveau(d.path().join("sous").join("historique.jsonl"));
        let a = h.ajouter(exec("a", "sortie A")).unwrap();
        let b = h.ajouter(exec("b", "sortie B")).unwrap();
        assert_eq!((a.id, b.id), (1, 2));
        let l = h.lister(10);
        assert_eq!(l.iter().map(|e| e.action_id.as_str()).collect::<Vec<_>>(), vec!["b", "a"], "récent d'abord");
        assert!(l[0].sortie.is_empty(), "la liste n'embarque pas la sortie");
        assert_eq!(h.detail(1).unwrap().sortie, "sortie A");
        assert!(h.detail(99).is_none());
    }

    #[test]
    fn limite_et_lignes_invalides_ignorees() {
        let d = tempfile::tempdir().unwrap();
        let h = Historique::nouveau(d.path().join("h.jsonl"));
        for i in 0..5 {
            h.ajouter(exec(&format!("a{i}"), "")).unwrap();
        }
        std::fs::OpenOptions::new().append(true).open(h.chemin()).unwrap().write_all(b"ligne corrompue\n").unwrap();
        assert_eq!(h.lister(3).len(), 3);
        assert_eq!(h.lister(100).len(), 5);
    }

    #[test]
    fn sortie_tronquee_a_la_fin() {
        let mut e = exec("a", &"x".repeat(SORTIE_MAX + 500));
        e.tronquer();
        assert!(e.sortie.starts_with("[… début tronqué"));
        assert!(e.sortie.chars().count() < SORTIE_MAX + 100);
    }
}
