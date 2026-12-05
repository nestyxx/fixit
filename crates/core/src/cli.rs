//! Mode ligne de commande : `Fixit.exe --reparer --silencieux`, `--nettoyer`, etc.
//!
//! Les anciennes options des scripts (`-R`, `-C`, `-B`, `-F`, `-Y`, `-L`, `-H`) sont conservées comme alias.
//! Codes de retour : voir [`crate::codes`].

use std::sync::atomic::AtomicBool;

use crate::catalogue;
use crate::codes;
use crate::moteur::{Demande, Evenement, Moteur};
use crate::historique::Statut;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub aide: bool,
    pub version: bool,
    pub diagnostic: bool,
    /// Identifiants d'actions à exécuter, dans l'ordre.
    pub actions: Vec<String>,
    pub silencieux: bool,
    pub simulation: bool,
    pub forcer: bool,
    /// `--atelier` : mode atelier (Windows 11 non maintenu accepté).
    pub atelier: bool,
    pub sans_point_restauration: bool,
    /// Paramètres des actions (`--param=nom=valeur`).
    pub params: Vec<(String, String)>,
    /// `--lister` : affiche le catalogue des actions.
    pub lister: bool,
    /// `--problemes` : analyse les problèmes connus (lecture seule).
    pub problemes: bool,
}

/// Y a-t-il une option de mode ligne de commande ? Sans option, l'application s'ouvre en fenêtre.
pub fn est_mode_console(args: &[String]) -> bool {
    args.iter().any(|a| a.starts_with('-') || a == "/?")
}

/// Analyse les arguments (sans le nom du programme). Erreur : message en français, code 2.
pub fn analyser(args: &[String]) -> Result<Options, String> {
    let mut o = Options::default();
    let mut mode: Option<&str> = None;
    let mut niveau_complet = false;
    let mut journaux = false;
    for a in args {
        match a.to_lowercase().as_str() {
            "-h" | "-help" | "--aide" | "--help" | "/?" => o.aide = true,
            "--version" => o.version = true,
            "--diagnostic" => o.diagnostic = true,
            "--lister" => o.lister = true,
            "--problemes" => o.problemes = true,
            "-r" | "-repair" | "--reparer" => mode = Some("reparation"),
            "-c" | "-clean" | "--nettoyer" => mode = Some("nettoyage"),
            "-b" | "--basique" => niveau_complet = false,
            "-f" | "--complet" => niveau_complet = true,
            "-y" | "--silencieux" => o.silencieux = true,
            "-l" | "--journaux" => journaux = true,
            "--simulation" => o.simulation = true,
            "--forcer" => o.forcer = true,
            "--atelier" => o.atelier = true,
            "--sans-point-restauration" => o.sans_point_restauration = true,
            "--action" => return Err("--action attend un identifiant (ex. --action rapide.reseau)".into()),
            autre if autre.starts_with("--param=") => {
                let reste = &a["--param=".len()..];
                match reste.split_once('=') {
                    Some((k, v)) if !k.trim().is_empty() => o.params.push((k.trim().to_string(), v.to_string())),
                    _ => return Err("--param attend nom=valeur (ex. --param=interface=Ethernet)".into()),
                }
            }
            autre if autre.starts_with("--action=") => {
                let id = &a["--action=".len()..];
                if catalogue::trouver(id).is_none() {
                    return Err(format!("Action inconnue : {id}"));
                }
                o.actions.push(id.to_string());
            }
            _ => return Err(format!("Option inconnue : {a}")),
        }
    }
    if let Some(m) = mode {
        o.actions.push(format!("{m}.{}", if niveau_complet { "complete" } else { "basique" }).replace("nettoyage.complete", "nettoyage.complet"));
    }
    if journaux {
        if mode != Some("nettoyage") {
            return Err("-L (effacer les journaux d'événements) ne s'utilise qu'avec -C / --nettoyer".into());
        }
        o.actions.push("nettoyage.journaux-evenements".into());
    }
    for id in &o.actions {
        if catalogue::trouver(id).is_none() {
            return Err(format!("Action inconnue : {id}"));
        }
    }
    if !o.aide && !o.version && !o.diagnostic && !o.lister && !o.problemes && o.actions.is_empty() {
        return Err("Aucune action demandée (utilisez --aide).".into());
    }
    Ok(o)
}

pub fn aide() -> String {
    format!(
        "Fixit {v} - nettoyage et réparation de Windows 11\n\n\
Utilisation : Fixit.exe [options]   (sans option : ouvre la fenêtre)\n\n\
  --reparer, -R          Réparation (SFC, DISM, chkdsk, Windows Update, réseau...)\n\
  --nettoyer, -C         Nettoyage (fichiers temporaires, caches...)\n\
  --basique, -B          Niveau basique (par défaut)\n\
  --complet, -F          Niveau complet\n\
  --journaux, -L         Avec -C : efface aussi les journaux d'événements (sauvegarde .evtx avant)\n\
  --action=<id>          Exécute une action précise du catalogue\n\
  --param=nom=valeur     Paramètre d'une action (répétable), ex. --param=interface=Ethernet
\n  --lister               Liste les actions du catalogue (identifiant, risque, libellé)
\n  --problemes            Analyse les problèmes connus de Windows (lecture seule)
\n  --diagnostic           Affiche l'état du poste (lecture seule)\n\
  --silencieux, -Y       Aucune question (confirme les actions demandées)\n\
  --simulation           Décrit les commandes sans les lancer\n\
  --forcer               Autorise les actions refusées sur un poste géré (domaine, Entra ID)\n\
  --atelier              Mode atelier : agit aussi sur un Windows 11 dont la version n'est plus maintenue (jamais Windows 10 ni serveur)\n\
  --sans-point-restauration  Continue même si le point de restauration est impossible\n\
  --version              Affiche la version\n\
  --aide, -H             Affiche cette aide\n\n\
Codes de retour : 0 réussi, 1 étape en échec, 2 option invalide, 3 point de restauration impossible,\n\
4 poste géré (refusé), 5 droits administrateur manquants, 6 version de Windows non prise en charge.\n\
Journal : C:\\fixit-log.txt\n",
        v = crate::VERSION
    )
}

/// Exécute les actions demandées. `ecrire` reçoit chaque ligne à afficher, `confirmer` pose une question O/N.
/// Retourne le code de retour du programme : le premier code non nul rencontré, sinon 0.
pub fn lancer(moteur: &Moteur, o: &Options, annule: &AtomicBool, ecrire: &mut dyn FnMut(&str), confirmer: &mut dyn FnMut(&str) -> bool) -> i32 {
    if o.aide {
        ecrire(&aide());
        return codes::OK;
    }
    if o.version {
        ecrire(&format!("Fixit {}", crate::VERSION));
        return codes::OK;
    }
    if o.lister {
        for a in catalogue::toutes_les_actions() {
            ecrire(&format!("{:<44} {:<8} {}", a.id, format!("{:?}", a.risque).to_lowercase(), a.libelle));
        }
        return codes::OK;
    }
    if o.problemes {
        let fiches = crate::problemes::charger();
        let constats = crate::problemes::detecter_tout(moteur.systeme.as_ref());
        ecrire(&crate::problemes::formater_rapport(&fiches, &constats));
        return codes::OK;
    }
    if o.diagnostic {
        let r = crate::diagnostic::executer(moteur.systeme.as_ref());
        let (u, p) = moteur.systeme.identite();
        ecrire(&crate::diagnostic::formater(&r, &p, &u, &chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()));
        return codes::OK;
    }
    let mut retour = codes::OK;
    for id in &o.actions {
        let Some(action) = catalogue::trouver(id) else { return codes::OPTION_INVALIDE };
        let mut demande = Demande::pour(id);
        demande.simulation = o.simulation;
        demande.forcer = o.forcer;
        demande.mode_atelier = o.atelier;
        demande.sans_point_restauration = o.sans_point_restauration;
        for (k, v) in &o.params {
            demande.parametres.insert(k.clone(), v.clone());
        }
        if o.silencieux {
            demande.confirme = true;
        } else {
            let mut question = format!("{} - {}", action.libelle, action.description);
            if let Some(a) = &action.avertissement {
                question.push_str(&format!("\n  Attention : {a}"));
            }
            demande.confirme = confirmer(&question);
            if !demande.confirme {
                ecrire(&format!("Ignoré : {}", action.libelle));
                continue;
            }
        }
        // Confirmation forte : en ligne de commande, elle ne peut venir que de l'utilisateur au clavier.
        if let Some(texte) = &action.confirmation_forte {
            if o.silencieux {
                ecrire(&format!("Refusé : « {} » demande une confirmation écrite, impossible avec --silencieux.", action.libelle));
                retour = if retour == codes::OK { codes::OPTION_INVALIDE } else { retour };
                continue;
            }
            demande.confirmation_texte = Some(if confirmer(&format!("Pour confirmer, répondez O après avoir lu : {texte}")) { texte.clone() } else { String::new() });
        }
        let r = moteur.executer(&demande, annule, &mut |e| match e {
            Evenement::Debut { libelle, simulation, .. } => ecrire(&format!("== {libelle}{}", if simulation { " (simulation)" } else { "" })),
            Evenement::Etape { index, total, libelle } => ecrire(&format!("[{index}/{total}] {libelle}")),
            Evenement::Ligne { texte } => ecrire(&texte),
            Evenement::Fin { .. } => {}
        });
        if r.statut != Statut::Refuse {
            ecrire(&format!("-> {}", r.message));
        }
        if r.statut != Statut::Reussi && retour == codes::OK {
            retour = r.code_retour;
        }
    }
    retour
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn reparer_silencieux() {
        let o = analyser(&v(&["--reparer", "--silencieux"])).unwrap();
        assert_eq!(o.actions, vec!["reparation.basique"]);
        assert!(o.silencieux);
    }

    #[test]
    fn anciens_alias_et_niveau_complet() {
        let o = analyser(&v(&["-C", "-F", "-Y"])).unwrap();
        assert_eq!(o.actions, vec!["nettoyage.complet"]);
        let o = analyser(&v(&["-R", "-F"])).unwrap();
        assert_eq!(o.actions, vec!["reparation.complete"]);
    }

    #[test]
    fn journaux_seulement_avec_nettoyage() {
        assert!(analyser(&v(&["-R", "-L"])).is_err());
        let o = analyser(&v(&["-C", "-L"])).unwrap();
        assert_eq!(o.actions, vec!["nettoyage.basique", "nettoyage.journaux-evenements"]);
    }

    #[test]
    fn options_invalides() {
        assert!(analyser(&v(&["--nimportequoi"])).is_err());
        assert!(analyser(&v(&["--action=inexistante"])).is_err());
        assert!(analyser(&v(&[])).is_err());
    }

    #[test]
    fn aide_et_version_sans_action() {
        assert!(analyser(&v(&["--aide"])).unwrap().aide);
        assert!(analyser(&v(&["--version"])).unwrap().version);
        assert!(analyser(&v(&["--diagnostic"])).unwrap().diagnostic);
    }

    #[test]
    fn mode_console_detecte() {
        assert!(est_mode_console(&v(&["--reparer"])));
        assert!(!est_mode_console(&v(&[])));
    }

    #[test]
    fn composites_existent() {
        for id in ["reparation.basique", "reparation.complete", "nettoyage.basique", "nettoyage.complet", "nettoyage.journaux-evenements"] {
            assert!(catalogue::trouver(id).is_some(), "{id}");
        }
    }
}
