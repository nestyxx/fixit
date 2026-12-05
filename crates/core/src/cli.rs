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
    /// `--json` : sortie JSON sur la sortie standard (voir `contrat`).
    pub json: bool,
    /// `--origine=<texte>` : qui demande (ex. `support`) ; inscrit au journal et au JSON.
    pub origine: Option<String>,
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
            "--json" => o.json = true,
            "--sans-point-restauration" => o.sans_point_restauration = true,
            "--action" => return Err("--action attend un identifiant (ex. --action rapide.reseau)".into()),
            autre if autre.starts_with("--origine=") => {
                let v = &a["--origine=".len()..];
                if !crate::contrat::origine_valide(v) {
                    return Err("--origine attend un texte court (lettres, chiffres, point, tiret, souligné), ex. --origine=support".into());
                }
                o.origine = Some(v.to_string());
            }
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
    if o.json && !o.silencieux && !o.actions.is_empty() && !o.simulation {
        return Err("--json avec une action demande --silencieux (aucune question n'est posée en sortie JSON).".into());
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
  --json                 Sortie JSON (avec --lister, --diagnostic, --problemes, --version, ou une action avec --silencieux)
  --origine=<texte>      Inscrit qui demande (ex. support) au journal et au JSON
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
        if o.json {
            ecrire(&crate::contrat::version().to_string());
        } else {
            ecrire(&format!("Fixit {}", crate::VERSION));
        }
        return codes::OK;
    }
    if o.lister {
        if o.json {
            ecrire(&serde_json::to_string_pretty(&crate::contrat::catalogue(&catalogue::toutes_les_actions(), &crate::problemes::charger())).unwrap_or_default());
            return codes::OK;
        }
        for a in catalogue::toutes_les_actions() {
            ecrire(&format!("{:<44} {:<8} {}", a.id, format!("{:?}", a.risque).to_lowercase(), a.libelle));
        }
        return codes::OK;
    }
    if o.problemes {
        let fiches = crate::problemes::charger();
        let constats = crate::problemes::detecter_tout(moteur.systeme.as_ref());
        let rapport = crate::problemes::formater_rapport(&fiches, &constats);
        if o.json {
            let resume = rapport.lines().next().unwrap_or_default().to_string();
            ecrire(&crate::contrat::enveloppe(serde_json::json!({ "resume": resume, "constats": constats })).to_string());
        } else {
            ecrire(&rapport);
        }
        return codes::OK;
    }
    if o.diagnostic {
        let r = crate::diagnostic::executer(moteur.systeme.as_ref());
        let (u, p) = moteur.systeme.identite();
        if o.json {
            let date = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
            ecrire(&crate::contrat::enveloppe(serde_json::json!({ "poste": p, "utilisateur": u, "date": date, "rubriques": r })).to_string());
            return codes::OK;
        }
        ecrire(&crate::diagnostic::formater(&r, &p, &u, &chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()));
        return codes::OK;
    }
    let mut retour = codes::OK;
    // En sortie JSON, aucune question n'est posée et rien n'est écrit avant le document final.
    let sans_question = o.silencieux || o.json;
    let mut resultats: Vec<serde_json::Value> = Vec::new();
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
        if sans_question {
            demande.confirme = true;
        } else {
            let mut question = format!("{} - {}", action.libelle, action.description);
            if let Some(a) = &action.avertissement {
                question.push_str(&format!("
  Attention : {a}"));
            }
            demande.confirme = confirmer(&question);
            if !demande.confirme {
                ecrire(&format!("Ignoré : {}", action.libelle));
                continue;
            }
        }
        // Confirmation forte : en ligne de commande, elle ne peut venir que de l'utilisateur au clavier.
        if let Some(texte) = &action.confirmation_forte {
            if sans_question {
                let message = format!("Refusé : « {} » demande une confirmation écrite, impossible avec --silencieux.", action.libelle);
                if o.json {
                    resultats.push(serde_json::json!({ "action_id": id, "libelle": action.libelle, "statut": "refuse", "code": codes::OPTION_INVALIDE, "message": message, "duree_ms": 0, "execution_id": null, "sortie": [] }));
                } else {
                    ecrire(&message);
                }
                retour = if retour == codes::OK { codes::OPTION_INVALIDE } else { retour };
                continue;
            }
            demande.confirmation_texte = Some(if confirmer(&format!("Pour confirmer, répondez O après avoir lu : {texte}")) { texte.clone() } else { String::new() });
        }
        let mut sortie: Vec<String> = Vec::new();
        let r = moteur.executer(&demande, annule, &mut |e| {
            if o.json {
                if let Evenement::Ligne { texte } = e {
                    sortie.push(texte);
                }
                return;
            }
            match e {
                Evenement::Debut { libelle, simulation, .. } => ecrire(&format!("== {libelle}{}", if simulation { " (simulation)" } else { "" })),
                Evenement::Etape { index, total, libelle } => ecrire(&format!("[{index}/{total}] {libelle}")),
                Evenement::Ligne { texte } => ecrire(&texte),
                Evenement::Fin { .. } => {}
            }
        });
        if o.json {
            // Une sortie sensible (clé Wi-Fi) n'est ni journalisée ni renvoyée.
            let sortie = if action.sortie_sensible { vec!["(sortie sensible non renvoyée)".to_string()] } else { sortie };
            resultats.push(serde_json::json!({ "action_id": id, "libelle": action.libelle, "statut": r.statut, "code": r.code_retour, "message": r.message, "duree_ms": r.duree_ms, "execution_id": r.execution_id, "sortie": sortie }));
        } else if r.statut != Statut::Refuse {
            ecrire(&format!("-> {}", r.message));
        }
        if r.statut != Statut::Reussi && retour == codes::OK {
            retour = r.code_retour;
        }
    }
    if o.json {
        ecrire(&crate::contrat::enveloppe(serde_json::json!({ "origine": o.origine, "simulation": o.simulation, "code": retour, "resultats": resultats })).to_string());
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

    #[test]
    fn json_et_origine() {
        let o = analyser(&v(&["--lister", "--json"])).unwrap();
        assert!(o.json && o.lister);
        let o = analyser(&v(&["--action=rapide.reseau", "--silencieux", "--json", "--origine=support"])).unwrap();
        assert_eq!(o.origine.as_deref(), Some("support"));
        assert!(analyser(&v(&["--action=rapide.reseau", "--json"])).is_err(), "une action en JSON exige --silencieux");
        assert!(analyser(&v(&["--action=rapide.reseau", "--json", "--simulation"])).is_ok());
        assert!(analyser(&v(&["--diagnostic", "--origine=a b"])).is_err());
    }

    #[test]
    fn sortie_json_d_une_action_en_simulation() {
        use crate::moteur::tests::{Enregistreur, moteur_avec, systeme_ok};
        use std::sync::Arc;
        let (m, _d) = moteur_avec(systeme_ok(), Arc::new(Enregistreur::default()));
        let o = analyser(&v(&["--action=rapide.reseau", "--simulation", "--json", "--origine=support"])).unwrap();
        let mut sortie: Vec<String> = vec![];
        let code = lancer(&m, &o, &AtomicBool::new(false), &mut |l| sortie.push(l.to_string()), &mut |_| panic!("aucune question en JSON"));
        assert_eq!(sortie.len(), 1, "un seul document JSON, rien d'autre");
        let j: serde_json::Value = serde_json::from_str(&sortie[0]).unwrap();
        assert_eq!(j["code"], code);
        assert_eq!(j["origine"], "support");
        assert_eq!(j["simulation"], true);
        assert_eq!(j["resultats"][0]["action_id"], "rapide.reseau");
        assert_eq!(j["resultats"][0]["statut"], "reussi");
        assert_eq!(j["schema"], crate::contrat::SCHEMA);
    }

    #[test]
    fn sortie_json_version_et_catalogue() {
        use crate::moteur::tests::{Enregistreur, moteur_avec, systeme_ok};
        use std::sync::Arc;
        let (m, _d) = moteur_avec(systeme_ok(), Arc::new(Enregistreur::default()));
        for (args, cle) in [(vec!["--version", "--json"], "fixit_version"), (vec!["--lister", "--json"], "actions")] {
            let o = analyser(&v(&args)).unwrap();
            let mut sortie: Vec<String> = vec![];
            lancer(&m, &o, &AtomicBool::new(false), &mut |l| sortie.push(l.to_string()), &mut |_| false);
            let j: serde_json::Value = serde_json::from_str(&sortie.join("
")).unwrap();
            assert!(j.get(cle).is_some(), "{cle}");
        }
    }
}
