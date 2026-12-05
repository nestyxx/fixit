//! Le moteur : applique les garde-fous, journalise, exécute les commandes d'une action et garde l'historique.
//!
//! Ordre des contrôles (le même que les anciens scripts) : journal inscriptible, paramètres, version de Windows
//! (code 6), droits administrateur (5), poste géré (4), confirmation, prérequis, point de restauration (3).
//! Aucune commande n'est lancée sans que le journal `C:\fixit-log.txt` ait pu être écrit.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::action::{remplacer, valider_parametre, Action, Commande, Genre, Prerequis, Risque, Valeurs};
use crate::catalogue;
use crate::codes;
use crate::executeur::{decrire_commande, Executeur, CODE_ANNULE};
use crate::historique::{Execution, Historique, Statut};
use crate::journal::Journal;
use crate::systeme::{dossier_donnees, exe_permanent, lecteur_systeme, Systeme};
use crate::versions::{self, Regles, Verdict};

/// Ce que l'utilisateur (ou la ligne de commande) demande.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Demande {
    pub action_id: String,
    #[serde(default)]
    pub parametres: Valeurs,
    /// L'utilisateur a confirmé (obligatoire à partir du risque « moyen »).
    #[serde(default)]
    pub confirme: bool,
    /// Texte recopié pour une confirmation forte.
    #[serde(default)]
    pub confirmation_texte: Option<String>,
    /// Mode simulation : les commandes sont décrites et journalisées, pas exécutées.
    #[serde(default)]
    pub simulation: bool,
    /// `--forcer` : autorise les actions refusées sur poste géré.
    #[serde(default)]
    pub forcer: bool,
    /// Continue même si le point de restauration est impossible (option explicite).
    #[serde(default)]
    pub sans_point_restauration: bool,
    /// **Mode atelier** : agit sur un Windows 11 poste de travail dont la version n'est plus maintenue (refus code 6 levé,
    /// journalisé). Jamais pour un serveur, une build trop ancienne ou une version illisible.
    #[serde(default)]
    pub mode_atelier: bool,
}

impl Demande {
    pub fn pour(action_id: &str) -> Self {
        Self { action_id: action_id.into(), ..Default::default() }
    }
}

/// Événements envoyés à l'interface pendant l'exécution.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Evenement {
    Debut { action_id: String, libelle: String, total: usize, simulation: bool },
    Etape { index: usize, total: usize, libelle: String },
    Ligne { texte: String },
    Fin { statut: Statut, code: i32 },
}

#[derive(Debug, Clone, Serialize)]
pub struct Resultat {
    pub statut: Statut,
    /// Code de retour au sens du mode ligne de commande (0, 1, 2, 3, 4, 5, 6).
    pub code_retour: i32,
    pub message: String,
    pub duree_ms: u64,
    pub execution_id: Option<u64>,
}

pub struct Moteur {
    pub systeme: Arc<dyn Systeme>,
    executeur: Arc<dyn Executeur>,
    pub journal: Arc<Journal>,
    pub historique: Arc<Historique>,
    pub regles: Regles,
    verdict_os: Mutex<Option<Verdict>>,
    /// Le refus de version peut-il être levé en mode atelier ? (calculé avec le verdict)
    atelier_possible: Mutex<bool>,
    point_restauration: Mutex<Option<Instant>>,
}

/// Script de détection d'un poste géré (domaine ou Entra ID) : lecture seule.
pub const SCRIPT_POSTE_GERE: &str = "$d = (Get-CimInstance Win32_ComputerSystem).PartOfDomain; $a = [bool](dsregcmd /status | Select-String 'AzureAdJoined\\s*:\\s*YES'); 'domaine={0} entra={1}' -f $d, $a";

/// `Some("un domaine")`, `Some("Entra ID")` ou `None` (poste non géré).
pub fn analyser_poste_gere(texte: &str) -> Option<String> {
    let t = texte.to_lowercase();
    if t.contains("domaine=true") {
        Some("un domaine".into())
    } else if t.contains("entra=true") {
        Some("Entra ID".into())
    } else {
        None
    }
}

fn script_point_restauration(id_action: &str) -> String {
    format!(
        "$k = 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore'; New-ItemProperty -Path $k -Name SystemRestorePointCreationFrequency -Value 0 -PropertyType DWord -Force | Out-Null; $rc = 0; try {{ Enable-ComputerRestore -Drive ($env:SystemDrive + '\\'); Checkpoint-Computer -Description 'Fixit {id_action}' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop; Write-Host 'Point de restauration créé.' }} catch {{ Write-Host $_.Exception.Message; $rc = 1 }} finally {{ Remove-ItemProperty -Path $k -Name SystemRestorePointCreationFrequency -ErrorAction SilentlyContinue }}; exit $rc"
    )
}

fn echapper_ps(v: &str) -> String {
    v.replace('\'', "''")
}

impl Moteur {
    pub fn new(systeme: Arc<dyn Systeme>, executeur: Arc<dyn Executeur>, journal: Arc<Journal>, historique: Arc<Historique>) -> Self {
        Self { systeme, executeur, journal, historique, regles: Regles::embarquees(), verdict_os: Mutex::new(None), atelier_possible: Mutex::new(false), point_restauration: Mutex::new(None) }
    }

    /// Verdict sur la version de Windows (calculé une fois).
    pub fn verdict_os(&self) -> (Option<versions::InfoWindows>, Verdict) {
        let (info, v) = versions::controler(self.systeme.as_ref(), &self.regles);
        *self.atelier_possible.lock().unwrap() = info.as_ref().is_some_and(|i| versions::contournable(i, &self.regles));
        *self.verdict_os.lock().unwrap() = Some(v.clone());
        (info, v)
    }

    /// Le mode atelier peut-il lever le refus de version de ce poste ?
    pub fn atelier_possible(&self) -> bool {
        self.verdict_os_memo();
        *self.atelier_possible.lock().unwrap()
    }

    fn verdict_os_memo(&self) -> Verdict {
        if let Some(v) = self.verdict_os.lock().unwrap().clone() {
            return v;
        }
        self.verdict_os().1
    }

    pub fn journaliser_demarrage(&self, arguments: &str) {
        let (u, p) = self.systeme.identite();
        let _ = self.journal.ecrire("fixit", "==========================================================");
        let _ = self.journal.ecrire("fixit", &format!("DEMARRAGE Fixit {} - arguments [{arguments}]", crate::VERSION));
        let _ = self.journal.ecrire("fixit", &format!("Utilisateur {u} - poste {p}"));
        let (info, verdict) = self.verdict_os();
        match info {
            Some(i) => {
                let _ = self.journal.ecrire("fixit", &format!("Système détecté : build {}, type {} (1 = poste de travail), édition {}", i.build, i.type_produit, i.edition));
            }
            None => {
                let _ = self.journal.ecrire("fixit", "Système : version de Windows illisible");
            }
        }
        if verdict == Verdict::Ignore {
            let _ = self.journal.ecrire("fixit", "ATTENTION contrôle de version ignoré, FIXIT_ALLOW_UNSUPPORTED_OS=1, réservé aux machines de test");
        }
    }

    pub fn journaliser_fin(&self, code: i32) {
        let _ = self.journal.ecrire("fixit", &format!("FIN Fixit - code de retour {code}"));
    }

    fn valeurs_internes(&self) -> Valeurs {
        let env = |n: &str, defaut: &str| self.systeme.variable(n).unwrap_or_else(|| defaut.to_string());
        let mut v = Valeurs::new();
        v.insert("systemroot".into(), env("SystemRoot", "C:\\Windows"));
        v.insert("systemdrive".into(), lecteur_systeme(self.systeme.as_ref()));
        v.insert("programdata".into(), env("ProgramData", "C:\\ProgramData"));
        v.insert("appdata".into(), env("APPDATA", "C:\\Users\\Default\\AppData\\Roaming"));
        v.insert("localappdata".into(), env("LOCALAPPDATA", "C:\\Users\\Default\\AppData\\Local"));
        v.insert("exe_permanent".into(), exe_permanent(self.systeme.as_ref()));
        v.insert("dossier_donnees".into(), dossier_donnees(self.systeme.as_ref()));
        v.insert("horodatage".into(), chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string());
        v
    }

    /// Remplace les `{valeurs}` d'une commande. Dans un script PowerShell, les valeurs saisies voient leurs apostrophes doublées
    /// (elles sont toujours insérées entre apostrophes dans le catalogue).
    fn resoudre(&self, c: &Commande, valeurs: &Valeurs, valeurs_ps: &Valeurs) -> Result<Commande, String> {
        let r = |s: &str| remplacer(s, valeurs);
        let genre = match &c.genre {
            Genre::Exe { programme, args, entree } => Genre::Exe { programme: r(programme)?, args: args.iter().map(|a| r(a)).collect::<Result<_, _>>()?, entree: entree.clone() },
            Genre::PowerShell { script } => Genre::PowerShell { script: remplacer(script, valeurs_ps)? },
            Genre::ViderDossier { chemin, recursif } => Genre::ViderDossier { chemin: r(chemin)?, recursif: *recursif },
            Genre::Lancer { programme, args } => Genre::Lancer { programme: r(programme)?, args: args.iter().map(|a| r(a)).collect::<Result<_, _>>()? },
            Genre::Info { message } => Genre::Info { message: r(message)? },
        };
        Ok(Commande { libelle: c.libelle.clone(), genre, echec_tolere: c.echec_tolere, bloquant: c.bloquant })
    }

    fn refus(&self, action: Option<&Action>, demande: &Demande, code: i32, message: &str, debut: Instant, sink: &mut dyn FnMut(Evenement)) -> Resultat {
        let _ = self.journal.ecrire("moteur", &format!("REFUSE {} : {message}", demande.action_id));
        sink(Evenement::Ligne { texte: format!("Refusé : {message}") });
        sink(Evenement::Fin { statut: Statut::Refuse, code });
        let id = self.enregistrer(action, demande, Statut::Refuse, code, debut, message.to_string());
        Resultat { statut: Statut::Refuse, code_retour: code, message: message.into(), duree_ms: debut.elapsed().as_millis() as u64, execution_id: id }
    }

    fn enregistrer(&self, action: Option<&Action>, demande: &Demande, statut: Statut, code: i32, debut: Instant, sortie: String) -> Option<u64> {
        let (u, p) = self.systeme.identite();
        let e = Execution {
            id: 0,
            debut: chrono::Utc::now().timestamp() - debut.elapsed().as_secs() as i64,
            action_id: demande.action_id.clone(),
            libelle: action.map(|a| a.libelle.clone()).unwrap_or_else(|| demande.action_id.clone()),
            statut,
            code,
            duree_ms: debut.elapsed().as_millis() as u64,
            simulation: demande.simulation,
            utilisateur: format!("{u}@{p}"),
            version_fixit: crate::VERSION.into(),
            sortie,
        };
        self.historique.ajouter(e).ok().map(|e| e.id)
    }

    /// Exécute une demande de bout en bout.
    pub fn executer(&self, demande: &Demande, annule: &AtomicBool, sink: &mut dyn FnMut(Evenement)) -> Resultat {
        let debut = Instant::now();
        let Some(action) = catalogue::trouver(&demande.action_id) else {
            let _ = self.journal.ecrire("moteur", &format!("ERREUR action inconnue : {}", demande.action_id));
            sink(Evenement::Fin { statut: Statut::Refuse, code: codes::OPTION_INVALIDE });
            return Resultat { statut: Statut::Refuse, code_retour: codes::OPTION_INVALIDE, message: format!("Action inconnue : {}", demande.action_id), duree_ms: 0, execution_id: None };
        };

        // 1. Pas d'action sans journal (les lectures seules n'agissent sur rien).
        if let Err(e) = self.journal.ecrire("moteur", &format!("ACTION demandée : {} ({}){}", action.id, action.libelle, if demande.simulation { " [simulation]" } else { "" }))
            && action.risque != Risque::Lecture {
                let msg = format!("Le journal est inaccessible, l'action est bloquée : {e}");
                sink(Evenement::Ligne { texte: msg.clone() });
                sink(Evenement::Fin { statut: Statut::Refuse, code: codes::ETAPE_ECHOUEE });
                return Resultat { statut: Statut::Refuse, code_retour: codes::ETAPE_ECHOUEE, message: msg, duree_ms: 0, execution_id: None };
            }
        if !demande.parametres.is_empty() {
            let texte = if action.sortie_sensible {
                "[valeurs masquées]".to_string()
            } else {
                demande.parametres.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(", ")
            };
            let _ = self.journal.ecrire("moteur", &format!("Paramètres : {texte}"));
        }

        // 2. Paramètres
        let mut valeurs = self.valeurs_internes();
        let mut valeurs_ps = valeurs.clone();
        for p in &action.parametres {
            match demande.parametres.get(&p.id).map(|s| s.trim()) {
                Some(v) if !v.is_empty() => {
                    if let Err(e) = valider_parametre(p.genre, v) {
                        return self.refus(Some(&action), demande, codes::OPTION_INVALIDE, &format!("{} : {e}", p.libelle), debut, sink);
                    }
                    valeurs.insert(p.id.clone(), v.to_string());
                    valeurs_ps.insert(p.id.clone(), echapper_ps(v));
                }
                _ if p.obligatoire => return self.refus(Some(&action), demande, codes::OPTION_INVALIDE, &format!("{} : valeur obligatoire.", p.libelle), debut, sink),
                _ => {}
            }
        }

        // 3. Version de Windows, droits, poste géré
        if action.risque != Risque::Lecture {
            if let Verdict::Refuse { raison } = self.verdict_os_memo() {
                if demande.mode_atelier && self.atelier_possible() {
                    let _ = self.journal.ecrire("moteur", &format!("ATTENTION mode atelier : {} lancée malgré le refus de version ({raison})", action.id));
                } else {
                    return self.refus(Some(&action), demande, codes::WINDOWS_NON_PRIS_EN_CHARGE, &raison, debut, sink);
                }
            }
            if !demande.simulation && !self.systeme.est_administrateur() {
                return self.refus(Some(&action), demande, codes::PAS_ADMINISTRATEUR, "Fixit n'est pas exécuté avec les droits administrateur.", debut, sink);
            }
        }
        if action.refuse_si_gere && !demande.forcer {
            let s = self.systeme.powershell(SCRIPT_POSTE_GERE);
            if s.code != 0 {
                return self.refus(Some(&action), demande, codes::REFUSE_POSTE_GERE, "Impossible de vérifier si ce poste est géré (domaine, Entra ID). Utilisez --forcer pour passer outre.", debut, sink);
            }
            if let Some(gere) = analyser_poste_gere(&s.texte) {
                return self.refus(Some(&action), demande, codes::REFUSE_POSTE_GERE, &format!("Ce poste est géré, joint à {gere} : les stratégies de l'organisation gèrent ces réglages. Utilisez --forcer pour passer outre."), debut, sink);
            }
        }

        // 4. Confirmation
        if action.risque.demande_confirmation() && !demande.confirme {
            return self.refus(Some(&action), demande, codes::OPTION_INVALIDE, "Confirmation requise pour cette action.", debut, sink);
        }
        if let Some(attendu) = &action.confirmation_forte
            && demande.confirmation_texte.as_deref().map(str::trim) != Some(attendu.as_str()) {
                return self.refus(Some(&action), demande, codes::OPTION_INVALIDE, &format!("Confirmation forte requise : tapez {attendu}."), debut, sink);
            }
        if action.risque.demande_confirmation() {
            let _ = self.journal.ecrire("moteur", &format!("QUESTION {} : confirmée", action.id));
        }

        // 5. Prérequis
        for p in &action.prerequis {
            match p {
                Prerequis::ExePermanent => {
                    let chemin = exe_permanent(self.systeme.as_ref());
                    if !demande.simulation && !self.systeme.existe(&chemin) {
                        return self.refus(Some(&action), demande, codes::ETAPE_ECHOUEE, &format!("Copiez d'abord Fixit dans {chemin} (Réglages), les tâches planifiées y pointent."), debut, sink);
                    }
                }
            }
        }

        // 6. Commandes
        let mut commandes: Vec<Commande> = Vec::new();
        for c in &action.commandes {
            match self.resoudre(c, &valeurs, &valeurs_ps) {
                Ok(c) => commandes.push(c),
                Err(e) => return self.refus(Some(&action), demande, codes::ETAPE_ECHOUEE, &format!("Commande mal formée : {e}"), debut, sink),
            }
        }
        let point = action.point_restauration && self.systeme.variable("FIXIT_SKIP_RESTORE_POINT").as_deref() != Some("1");
        let total = commandes.len() + usize::from(point);
        sink(Evenement::Debut { action_id: action.id.clone(), libelle: action.libelle.clone(), total, simulation: demande.simulation });

        let mut sortie_complete = String::new();
        let journal = &self.journal;
        let sensible = action.sortie_sensible;
        let ecrire_ligne = |texte: &str, sink: &mut dyn FnMut(Evenement), sortie_complete: &mut String| {
            sink(Evenement::Ligne { texte: texte.to_string() });
            if sensible {
                return;
            }
            let _ = journal.ecrire(&action.id, texte);
            sortie_complete.push_str(texte);
            sortie_complete.push('\n');
        };

        let simulation = crate::executeur::ExecuteurSimulation;
        let exec: &dyn Executeur = if demande.simulation { &simulation } else { self.executeur.as_ref() };
        let mut index = 0;

        if action.point_restauration && !point {
            let _ = self.journal.ecrire("moteur", "ATTENTION point de restauration ignoré, FIXIT_SKIP_RESTORE_POINT=1, réservé aux machines de test");
        }
        if point {
            index += 1;
            sink(Evenement::Etape { index, total, libelle: "Création d'un point de restauration".into() });
            let recent = self.point_restauration.lock().unwrap().map(|t| t.elapsed() < Duration::from_secs(600)).unwrap_or(false);
            if recent {
                ecrire_ligne("Un point de restauration a déjà été créé il y a moins de 10 minutes.", sink, &mut sortie_complete);
            } else {
                let _ = self.journal.ecrire("moteur", "COMMANDE : point de restauration (Checkpoint-Computer)");
                let g = Genre::PowerShell { script: script_point_restauration(&action.id) };
                let code = exec.lancer(&g, annule, &mut |l| ecrire_ligne(l, sink, &mut sortie_complete));
                let _ = self.journal.ecrire("moteur", &format!("Point de restauration : code {code}"));
                if code == 0 {
                    *self.point_restauration.lock().unwrap() = Some(Instant::now());
                } else if demande.sans_point_restauration {
                    ecrire_ligne("ATTENTION : point de restauration impossible, l'action continue sur demande explicite.", sink, &mut sortie_complete);
                } else {
                    let msg = "Le point de restauration n'a pas pu être créé : action annulée (aucune modification faite).";
                    ecrire_ligne(msg, sink, &mut sortie_complete);
                    sink(Evenement::Fin { statut: Statut::Refuse, code: codes::POINT_RESTAURATION_IMPOSSIBLE });
                    let _ = self.journal.ecrire("moteur", &format!("REFUSE {} : {msg}", action.id));
                    let id = self.enregistrer(Some(&action), demande, Statut::Refuse, codes::POINT_RESTAURATION_IMPOSSIBLE, debut, sortie_complete);
                    return Resultat { statut: Statut::Refuse, code_retour: codes::POINT_RESTAURATION_IMPOSSIBLE, message: msg.into(), duree_ms: debut.elapsed().as_millis() as u64, execution_id: id };
                }
            }
        }

        let mut echecs = 0usize;
        let mut annule_par_utilisateur = false;
        for c in &commandes {
            if annule.load(Ordering::Relaxed) {
                annule_par_utilisateur = true;
                break;
            }
            index += 1;
            sink(Evenement::Etape { index, total, libelle: c.libelle.clone() });
            let _ = self.journal.ecrire(&action.id, &format!("COMMANDE : {}", if sensible { c.libelle.clone() } else { decrire_commande(&c.genre) }));
            let code = exec.lancer(&c.genre, annule, &mut |l| ecrire_ligne(l, sink, &mut sortie_complete));
            let _ = self.journal.ecrire(&action.id, &format!("COMMANDE terminée, code {code}"));
            if code == CODE_ANNULE {
                annule_par_utilisateur = true;
                break;
            }
            if code != 0 && !c.echec_tolere {
                echecs += 1;
                ecrire_ligne(&format!("ÉCHEC : {} (code {code})", c.libelle), sink, &mut sortie_complete);
                if c.bloquant {
                    ecrire_ligne("Étape bloquante : l'action s'arrête ici.", sink, &mut sortie_complete);
                    break;
                }
            }
        }

        let (statut, code_retour) = if annule_par_utilisateur {
            (Statut::Annule, codes::ETAPE_ECHOUEE)
        } else if echecs > 0 {
            (Statut::Echec, codes::ETAPE_ECHOUEE)
        } else {
            (Statut::Reussi, codes::OK)
        };
        let _ = self.journal.ecrire("moteur", &format!("FIN {} : {:?}, code {code_retour}", action.id, statut));
        sink(Evenement::Fin { statut, code: code_retour });
        let sortie_historique = if sensible { "(sortie non conservée : action sensible)".to_string() } else { sortie_complete };
        let id = self.enregistrer(Some(&action), demande, statut, code_retour, debut, sortie_historique);
        Resultat {
            statut,
            code_retour,
            message: match statut {
                Statut::Reussi => "Terminé.".into(),
                Statut::Annule => "Annulé.".into(),
                _ => format!("{echecs} étape(s) en échec."),
            },
            duree_ms: debut.elapsed().as_millis() as u64,
            execution_id: id,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::systeme::{Sortie, SystemeSimule};
    use std::sync::Mutex as M;

    /// Exécuteur de test : enregistre les commandes, renvoie des codes programmés.
    #[derive(Default)]
    pub struct Enregistreur {
        pub commandes: M<Vec<String>>,
        pub echecs: M<Vec<String>>, // fragments dont l'exécution renvoie 1
    }
    impl Executeur for Enregistreur {
        fn lancer(&self, genre: &Genre, _a: &AtomicBool, sortie: &mut dyn FnMut(&str)) -> i32 {
            let d = decrire_commande(genre);
            self.commandes.lock().unwrap().push(d.clone());
            sortie(&format!("sortie de {d}"));
            if self.echecs.lock().unwrap().iter().any(|f| d.contains(f.as_str())) { 1 } else { 0 }
        }
    }

    pub fn systeme_ok() -> SystemeSimule {
        SystemeSimule::new()
            .repond("Win32_OperatingSystem", Sortie::ok("26200 1 Professional"))
            .repond("PartOfDomain", Sortie::ok("domaine=False entra=False"))
            .avec_variable("SystemDrive", "C:")
            .avec_variable("SystemRoot", "C:\\Windows")
            .avec_variable("ProgramData", "C:\\ProgramData")
    }

    /// Comme `systeme_ok`, mais avec une autre version de Windows (« build type édition »).
    fn systeme_avec_os(os: &str) -> SystemeSimule {
        SystemeSimule::new()
            .repond("Win32_OperatingSystem", Sortie::ok(os))
            .repond("PartOfDomain", Sortie::ok("domaine=False entra=False"))
            .avec_variable("SystemDrive", "C:")
            .avec_variable("SystemRoot", "C:\\Windows")
            .avec_variable("ProgramData", "C:\\ProgramData")
    }

    pub(crate) fn moteur_avec(systeme: SystemeSimule, exec: Arc<Enregistreur>) -> (Moteur, tempfile::TempDir) {
        let d = tempfile::tempdir().unwrap();
        let j = Arc::new(Journal::nouveau(d.path().join("fixit-log.txt"), "u", "p"));
        let h = Arc::new(Historique::nouveau(d.path().join("historique.jsonl")));
        (Moteur::new(Arc::new(systeme), exec, j, h), d)
    }

    fn lancer(m: &Moteur, d: Demande) -> (Resultat, Vec<Evenement>) {
        let mut ev = vec![];
        let r = m.executer(&d, &AtomicBool::new(false), &mut |e| ev.push(e));
        (r, ev)
    }

    #[test]
    fn action_inconnue() {
        let (m, _d) = moteur_avec(systeme_ok(), Arc::new(Enregistreur::default()));
        let (r, _) = lancer(&m, Demande::pour("n'existe.pas"));
        assert_eq!(r.code_retour, codes::OPTION_INVALIDE);
    }

    #[test]
    fn reparation_reussie_est_journalisee_et_historisee() {
        let exec = Arc::new(Enregistreur::default());
        let (m, d) = moteur_avec(systeme_ok(), exec.clone());
        let (r, ev) = lancer(&m, Demande::pour("reparation.basique"));
        assert_eq!(r.code_retour, codes::OK);
        assert_eq!(r.statut, Statut::Reussi);
        let cmds = exec.commandes.lock().unwrap().clone();
        assert_eq!(cmds.len(), 3);
        assert!(cmds[0].starts_with("sfc /scannow"));
        let log = std::fs::read_to_string(d.path().join("fixit-log.txt")).unwrap();
        assert!(log.contains("COMMANDE : sfc /scannow"));
        assert!(log.contains("sortie de sfc /scannow"), "la sortie complète est journalisée");
        assert!(log.contains("| u@p |"));
        assert!(ev.iter().any(|e| matches!(e, Evenement::Fin { statut: Statut::Reussi, code: 0 })));
        let h = m.historique.lister(5);
        assert_eq!(h.len(), 1);
        assert_eq!(m.historique.detail(h[0].id).unwrap().action_id, "reparation.basique");
    }

    #[test]
    fn une_etape_en_echec_donne_le_code_1_et_continue() {
        let exec = Arc::new(Enregistreur::default());
        exec.echecs.lock().unwrap().push("sfc".into());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let (r, _) = lancer(&m, Demande::pour("reparation.basique"));
        assert_eq!(r.code_retour, codes::ETAPE_ECHOUEE);
        assert_eq!(r.statut, Statut::Echec);
        assert_eq!(exec.commandes.lock().unwrap().len(), 3, "les étapes suivantes sont exécutées");
    }

    #[test]
    fn etape_bloquante_arrete_l_action() {
        let exec = Arc::new(Enregistreur::default());
        exec.echecs.lock().unwrap().push("/validate".into());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let mut d = Demande::pour("outils.gpt-convertir");
        d.confirme = true;
        d.confirmation_texte = Some("CONVERTIR".into());
        d.parametres.insert("disque".into(), "0".into());
        let (r, _) = lancer(&m, d);
        assert_eq!(r.code_retour, codes::ETAPE_ECHOUEE);
        let cmds = exec.commandes.lock().unwrap().clone();
        assert!(cmds.iter().all(|c| !c.contains("/convert")), "pas de conversion si la validation échoue : {cmds:?}");
    }

    #[test]
    fn windows_non_pris_en_charge_code_6() {
        let s = SystemeSimule::new().repond("Win32_OperatingSystem", Sortie::ok("22631 1 Professional"));
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(s, exec.clone());
        let (r, _) = lancer(&m, Demande::pour("reparation.sfc"));
        assert_eq!(r.code_retour, codes::WINDOWS_NON_PRIS_EN_CHARGE);
        assert!(exec.commandes.lock().unwrap().is_empty());
    }

    #[test]
    fn mode_atelier_leve_le_refus_d_une_version_non_maintenue() {
        // 24H2 Professional : refusée normalement (fin de maintenance), acceptée en mode atelier.
        let s = || systeme_avec_os("26100 1 Professional");
        let (m, d) = moteur_avec(s(), Arc::new(Enregistreur::default()));
        let (r, _) = lancer(&m, Demande::pour("reparation.sfc"));
        assert_eq!(r.code_retour, codes::WINDOWS_NON_PRIS_EN_CHARGE);
        assert!(m.atelier_possible());
        let exec = Arc::new(Enregistreur::default());
        let (m, d2) = moteur_avec(s(), exec.clone());
        let mut dem = Demande::pour("reparation.sfc");
        dem.mode_atelier = true;
        let (r, _) = lancer(&m, dem);
        assert_eq!(r.code_retour, codes::OK, "{}", r.message);
        assert_eq!(exec.commandes.lock().unwrap().len(), 1);
        let log = std::fs::read_to_string(d2.path().join("fixit-log.txt")).unwrap();
        assert!(log.contains("mode atelier"), "le contournement est journalisé");
        drop(d);
    }

    #[test]
    fn mode_atelier_ne_leve_pas_le_refus_pour_un_serveur_ou_windows_10() {
        for texte in ["26100 3 ServerStandard", "19045 1 Professional", "22631 1 Professional"] {
            let s = systeme_avec_os(texte);
            let exec = Arc::new(Enregistreur::default());
            let (m, _d) = moteur_avec(s, exec.clone());
            let mut dem = Demande::pour("reparation.sfc");
            dem.mode_atelier = true;
            let (r, _) = lancer(&m, dem);
            assert_eq!(r.code_retour, codes::WINDOWS_NON_PRIS_EN_CHARGE, "{texte}");
            assert!(exec.commandes.lock().unwrap().is_empty(), "{texte}");
        }
    }

    #[test]
    fn pas_administrateur_code_5_sauf_simulation() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok().sans_administrateur(), exec.clone());
        let (r, _) = lancer(&m, Demande::pour("reparation.sfc"));
        assert_eq!(r.code_retour, codes::PAS_ADMINISTRATEUR);
        let mut d = Demande::pour("reparation.sfc");
        d.simulation = true;
        let (r2, _) = lancer(&m, d);
        assert_eq!(r2.code_retour, codes::OK, "la simulation n'exige pas les droits");
        assert!(exec.commandes.lock().unwrap().is_empty(), "rien n'est exécuté en simulation");
    }

    #[test]
    fn lecture_seule_n_exige_ni_droits_ni_windows_recent() {
        let s = SystemeSimule::new().repond("Win32_OperatingSystem", Sortie::ok("19045 1 Professional")).sans_administrateur();
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(s, exec.clone());
        let (r, _) = lancer(&m, Demande::pour("outils.ouvrir.infos-systeme"));
        assert_eq!(r.code_retour, codes::OK);
    }

    #[test]
    fn poste_gere_refuse_le_debloat_code_4_sauf_forcer() {
        let s = SystemeSimule::new().repond("PartOfDomain", Sortie::ok("domaine=True entra=False")).repond("Win32_OperatingSystem", Sortie::ok("26200 1 Professional")).avec_variable("SystemDrive", "C:").avec_variable("SystemRoot", "C:\\Windows").avec_variable("ProgramData", "C:\\ProgramData");
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(s, exec.clone());
        let mut d = Demande::pour("optimisation.debloat");
        d.confirme = true;
        d.sans_point_restauration = true;
        let (r, _) = lancer(&m, d.clone());
        assert_eq!(r.code_retour, codes::REFUSE_POSTE_GERE);
        assert!(exec.commandes.lock().unwrap().is_empty());
        d.forcer = true;
        d.simulation = true;
        let (r2, _) = lancer(&m, d);
        assert_eq!(r2.code_retour, codes::OK);
    }

    #[test]
    fn entra_id_est_un_poste_gere() {
        assert_eq!(analyser_poste_gere("domaine=False entra=True").as_deref(), Some("Entra ID"));
        assert_eq!(analyser_poste_gere("domaine=True entra=False").as_deref(), Some("un domaine"));
        assert_eq!(analyser_poste_gere("domaine=False entra=False"), None);
    }

    #[test]
    fn confirmation_requise_des_le_risque_moyen() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let (r, _) = lancer(&m, Demande::pour("nettoyage.basique"));
        assert_eq!(r.code_retour, codes::OPTION_INVALIDE);
        assert!(exec.commandes.lock().unwrap().is_empty());
        let mut d = Demande::pour("nettoyage.basique");
        d.confirme = true;
        let (r2, _) = lancer(&m, d);
        assert_eq!(r2.code_retour, codes::OK);
    }

    #[test]
    fn confirmation_forte_du_mbr_vers_gpt() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let mut d = Demande::pour("outils.gpt-convertir");
        d.confirme = true;
        d.parametres.insert("disque".into(), "0".into());
        let (r, _) = lancer(&m, d.clone());
        assert_eq!(r.code_retour, codes::OPTION_INVALIDE, "sans le mot de confirmation");
        d.confirmation_texte = Some("convertir".into());
        assert_eq!(lancer(&m, d.clone()).0.code_retour, codes::OPTION_INVALIDE, "casse respectée");
        d.confirmation_texte = Some("CONVERTIR".into());
        assert_eq!(lancer(&m, d).0.code_retour, codes::OK);
        let cmds = exec.commandes.lock().unwrap().clone();
        assert!(cmds.iter().any(|c| c.contains("mbr2gpt /convert /disk:0 /allowFullOS")));
    }

    #[test]
    fn parametres_valides_et_obligatoires() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let (r, _) = lancer(&m, Demande::pour("outils.gpt-valider"));
        assert_eq!(r.code_retour, codes::OPTION_INVALIDE, "disque obligatoire");
        let mut d = Demande::pour("outils.gpt-valider");
        d.parametres.insert("disque".into(), "0; format c:".into());
        assert_eq!(lancer(&m, d).0.code_retour, codes::OPTION_INVALIDE, "injection refusée");
        assert!(exec.commandes.lock().unwrap().is_empty());
    }

    #[test]
    fn point_de_restauration_obligatoire_puis_refus_code_3() {
        let exec = Arc::new(Enregistreur::default());
        exec.echecs.lock().unwrap().push("Checkpoint-Computer".into());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let mut d = Demande::pour("optimisation.services-courts");
        d.confirme = true;
        let (r, _) = lancer(&m, d.clone());
        assert_eq!(r.code_retour, codes::POINT_RESTAURATION_IMPOSSIBLE);
        let cmds = exec.commandes.lock().unwrap().clone();
        assert_eq!(cmds.len(), 1, "seul le point de restauration a été tenté : {cmds:?}");
        // avec l'option explicite, l'action continue
        d.sans_point_restauration = true;
        let (r2, _) = lancer(&m, d);
        assert_eq!(r2.code_retour, codes::OK);
        assert!(exec.commandes.lock().unwrap().iter().any(|c| c.starts_with("sc config Fax")));
    }

    #[test]
    fn point_de_restauration_ignore_par_variable_de_test() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok().avec_variable("FIXIT_SKIP_RESTORE_POINT", "1"), exec.clone());
        let mut d = Demande::pour("optimisation.services-courts");
        d.confirme = true;
        assert_eq!(lancer(&m, d).0.code_retour, codes::OK);
        assert!(exec.commandes.lock().unwrap().iter().all(|c| !c.contains("Checkpoint")));
    }

    #[test]
    fn journal_inaccessible_bloque_les_actions_risquees_mais_pas_les_lectures() {
        let d = tempfile::tempdir().unwrap();
        let j = Arc::new(Journal::nouveau(d.path(), "u", "p")); // un dossier : l'écriture échoue
        let h = Arc::new(Historique::nouveau(d.path().join("h.jsonl")));
        let exec = Arc::new(Enregistreur::default());
        let m = Moteur::new(Arc::new(systeme_ok()), exec.clone(), j, h);
        let (r, _) = lancer(&m, Demande::pour("reparation.sfc"));
        assert_eq!(r.code_retour, codes::ETAPE_ECHOUEE);
        assert!(exec.commandes.lock().unwrap().is_empty(), "aucune commande sans journal");
        let (r2, _) = lancer(&m, Demande::pour("outils.ouvrir.infos-systeme"));
        assert_eq!(r2.code_retour, codes::OK);
    }

    #[test]
    fn simulation_journalise_les_commandes_sans_les_executer() {
        let exec = Arc::new(Enregistreur::default());
        let (m, d) = moteur_avec(systeme_ok(), exec.clone());
        let mut dem = Demande::pour("reparation.complete");
        dem.simulation = true;
        let (r, ev) = lancer(&m, dem);
        assert_eq!(r.code_retour, codes::OK);
        assert!(exec.commandes.lock().unwrap().is_empty());
        let log = std::fs::read_to_string(d.path().join("fixit-log.txt")).unwrap();
        assert!(log.contains("[SIMULATION] sfc /scannow"));
        assert!(log.contains("[SIMULATION] dism /Online /Cleanup-Image /RestoreHealth"));
        assert!(ev.iter().any(|e| matches!(e, Evenement::Debut { simulation: true, .. })));
        assert!(m.historique.lister(1)[0].simulation);
    }

    #[test]
    fn cle_wifi_jamais_journalisee_ni_historisee() {
        let exec = Arc::new(Enregistreur::default());
        let (m, d) = moteur_avec(systeme_ok(), exec.clone());
        let mut dem = Demande::pour("outils.wifi-cle");
        dem.confirme = true;
        dem.parametres.insert("ssid".into(), "MonWifi".into());
        let mut lignes = vec![];
        let r = m.executer(&dem, &AtomicBool::new(false), &mut |e| {
            if let Evenement::Ligne { texte } = e {
                lignes.push(texte)
            }
        });
        assert_eq!(r.code_retour, codes::OK);
        assert!(lignes.iter().any(|l| l.contains("sortie de netsh")), "la sortie est affichée à l'écran");
        let log = std::fs::read_to_string(d.path().join("fixit-log.txt")).unwrap();
        assert!(!log.contains("sortie de netsh"), "mais jamais journalisée");
        assert!(!log.contains("MonWifi"), "ni le nom du réseau");
        let det = m.historique.detail(r.execution_id.unwrap()).unwrap();
        assert!(!det.sortie.contains("sortie de netsh"));
    }

    #[test]
    fn tache_planifiee_exige_l_exe_permanent() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let mut dem = Demande::pour("outils.tache-reparation");
        dem.confirme = true;
        let (r, _) = lancer(&m, dem.clone());
        assert_eq!(r.code_retour, codes::ETAPE_ECHOUEE);
        assert!(r.message.contains("Fixit.exe"));
        let (m2, _d2) = moteur_avec(systeme_ok().avec_fichier("C:\\ProgramData\\Fixit\\Fixit.exe"), exec.clone());
        let (r2, _) = lancer(&m2, dem);
        assert_eq!(r2.code_retour, codes::OK);
        let cmds = exec.commandes.lock().unwrap().clone();
        assert!(cmds.iter().any(|c| c.contains("schtasks /create /tn Fixit.AutoRepair") && c.contains("C:\\ProgramData\\Fixit\\Fixit.exe") && c.contains("--reparer --basique --silencieux")), "{cmds:?}");
    }

    #[test]
    fn apostrophes_doublees_dans_les_scripts_powershell() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let mut dem = Demande::pour("optimisation.appx-reenregistrer-une");
        dem.parametres.insert("package".into(), "Mon.Paquet_1.0".into());
        let (r, _) = lancer(&m, dem);
        assert_eq!(r.code_retour, codes::OK);
        assert!(exec.commandes.lock().unwrap()[0].contains("-eq 'Mon.Paquet_1.0'"));
        assert_eq!(echapper_ps("l'a"), "l''a");
    }

    #[test]
    fn annulation_entre_deux_commandes() {
        let exec = Arc::new(Enregistreur::default());
        let (m, _d) = moteur_avec(systeme_ok(), exec.clone());
        let annule = AtomicBool::new(true);
        let r = m.executer(&Demande::pour("reparation.basique"), &annule, &mut |_| {});
        assert_eq!(r.statut, Statut::Annule);
        assert!(exec.commandes.lock().unwrap().is_empty());
    }

    #[test]
    fn tous_les_codes_du_mode_ligne_de_commande_sont_ceux_des_anciens_scripts() {
        assert_eq!(
            (codes::OK, codes::ETAPE_ECHOUEE, codes::OPTION_INVALIDE, codes::POINT_RESTAURATION_IMPOSSIBLE, codes::REFUSE_POSTE_GERE, codes::PAS_ADMINISTRATEUR, codes::WINDOWS_NON_PRIS_EN_CHARGE),
            (0, 1, 2, 3, 4, 5, 6)
        );
    }
}
