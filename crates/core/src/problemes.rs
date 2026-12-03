//! Catalogue des « problèmes connus » : des fiches embarquées dans l'exécutable (`data/problemes-connus.json`).
//!
//! Chaque fiche décrit un problème (symptômes, cause, versions, KB), sa **détection en lecture seule**, ses corrections
//! (actions du moteur), son retour arrière, son statut (confirmé / non confirmé / résolu) et ses sources.
//! La détection passe par `Systeme` : on la teste avec des données simulées, jamais sur un vrai poste.
//! Ajouter une fiche : voir `CONTRIBUTING.md`.

use serde::{Deserialize, Serialize};

use crate::action::{Action, Commande, Famille, Risque};
use crate::systeme::Systeme;

const DONNEES: &str = include_str!("../data/problemes-connus.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatutFiche {
    /// Confirmé par l'éditeur (Microsoft).
    Confirme,
    /// Piste non confirmée (atelier, forums) : toujours affichée comme telle.
    NonConfirme,
    /// Résolu par une mise à jour : la fiche reste, avec `resolu_par`.
    Resolu,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub titre: String,
    pub url: String,
    pub consulte_le: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correction {
    pub action_id: String,
    pub libelle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fiche {
    pub id: String,
    pub titre: String,
    /// Étiquettes de filtre : `ne_demarre_plus`, `windows_update`, `impression`, `reseau`…
    pub symptomes: Vec<String>,
    pub resume: String,
    pub cause: String,
    pub versions_windows: Vec<String>,
    pub kb_declencheur: Vec<String>,
    /// Identifiant du détecteur (fonction de ce module).
    pub detecteur: String,
    pub corrections: Vec<Correction>,
    pub retour_arriere: String,
    /// Script de secours pour WinRE (voir `secours`).
    pub script_secours: Option<String>,
    pub statut: StatutFiche,
    pub resolu_par: Option<String>,
    pub statut_detail: String,
    pub date_statut: String,
    pub sources: Vec<Source>,
    pub ajoute_le: String,
    pub version_fixit: String,
}

pub fn charger() -> Vec<Fiche> {
    serde_json::from_str(DONNEES).expect("data/problemes-connus.json invalide")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Etat {
    ARisque,
    NonConcerne,
    Corrige,
    NonVerifiable,
}

#[derive(Debug, Clone, Serialize)]
pub struct Constat {
    pub id: String,
    pub etat: Etat,
    pub resume: String,
    pub details: Vec<String>,
}

impl Constat {
    fn nouveau(id: &str, etat: Etat, resume: &str, details: Vec<String>) -> Self {
        Self { id: id.into(), etat, resume: resume.into(), details }
    }
}

// ------------------------------------------------------------------------------------------ PxHlpa64.sys

const SEUIL_PXHLPA64: [u32; 3] = [3, 1, 17];
const KB_PXHLPA64: [&str; 3] = ["KB5127936", "KB5132061", "KB5127653"];

fn chemin_pilote(systeme: &dyn Systeme) -> String {
    let racine = systeme.variable("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    format!("{}\\System32\\drivers\\PxHlpa64.sys", racine.trim_end_matches('\\'))
}

/// « 3.1.16.0 », « 3.1.16 (win7_rtm) »… devient [3, 1, 16].
pub fn analyser_version(texte: &str) -> Option<Vec<u32>> {
    let premier = texte.split_whitespace().next()?;
    let nombres: Option<Vec<u32>> = premier.split('.').map(|p| p.parse().ok()).collect();
    nombres.filter(|n| !n.is_empty())
}

/// `v < seuil` (comparaison numérique, les composants manquants valent 0).
pub fn version_inferieure(v: &[u32], seuil: &[u32]) -> bool {
    for i in 0..v.len().max(seuil.len()) {
        let a = v.get(i).copied().unwrap_or(0);
        let b = seuil.get(i).copied().unwrap_or(0);
        if a != b {
            return a < b;
        }
    }
    false
}

/// `(état VBS, services de sécurité en cours)` à partir de « vbs=2 services=1,2 ». VBS : 0 désactivée, 1 activée non démarrée, 2 en cours.
pub fn analyser_vbs(texte: &str) -> Option<(u32, Vec<u32>)> {
    let mut vbs = None;
    let mut services = vec![];
    for mot in texte.split_whitespace() {
        if let Some(v) = mot.strip_prefix("vbs=") {
            vbs = v.parse().ok();
        } else if let Some(s) = mot.strip_prefix("services=") {
            services = s.split(',').filter_map(|x| x.parse().ok()).collect();
        }
    }
    vbs.map(|v| (v, services))
}

fn detecter_pxhlpa64(id: &str, systeme: &dyn Systeme) -> Constat {
    let chemin = chemin_pilote(systeme);
    let ancien = format!("{chemin}.old");
    if !systeme.existe(&chemin) {
        if systeme.existe(&ancien) {
            return Constat::nouveau(id, Etat::Corrige, "Pilote déjà neutralisé (PxHlpa64.sys.old présent, PxHlpa64.sys absent).", vec![format!("Fichier : {ancien}")]);
        }
        return Constat::nouveau(id, Etat::NonConcerne, "Le pilote PxHlpa64.sys n'est pas installé : poste non concerné.", vec![]);
    }
    let v = systeme.powershell(&format!("(Get-Item -LiteralPath '{chemin}').VersionInfo.FileVersion"));
    let version = if v.code == 0 { analyser_version(v.texte.trim()) } else { None };
    let Some(version) = version else {
        return Constat::nouveau(id, Etat::NonVerifiable, "Le pilote est présent mais sa version est illisible.", vec![format!("Fichier : {chemin}"), "Vérifiez à la main : Propriétés > Détails > Version du fichier.".into()]);
    };
    let version_txt = version.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(".");
    if !version_inferieure(&version, &SEUIL_PXHLPA64) {
        return Constat::nouveau(id, Etat::NonConcerne, &format!("Pilote en version {version_txt} (3.1.17 ou plus) : poste non concerné."), vec![]);
    }
    let mut details = vec![format!("PxHlpa64.sys version {version_txt} (3.1.16 ou antérieure : concerné)")];
    let kb = systeme.powershell(&format!("Get-HotFix -ErrorAction SilentlyContinue | Where-Object {{ @({}) -contains $_.HotFixID }} | ForEach-Object {{ $_.HotFixID }}", KB_PXHLPA64.iter().map(|k| format!("'{k}'")).collect::<Vec<_>>().join(",")));
    let installes: Vec<String> = kb.texte.split_whitespace().filter(|k| k.starts_with("KB")).map(String::from).collect();
    if kb.code == 0 {
        details.push(if installes.is_empty() { "Aucune des mises à jour citées n'est installée.".to_string() } else { format!("Mise(s) à jour concernée(s) installée(s) : {}", installes.join(", ")) });
    }
    let vbs = systeme.powershell("$g = Get-CimInstance -ClassName Win32_DeviceGuard -Namespace root\\Microsoft\\Windows\\DeviceGuard -ErrorAction Stop; 'vbs={0} services={1}' -f $g.VirtualizationBasedSecurityStatus, ($g.SecurityServicesRunning -join ',')");
    let Some((etat_vbs, services)) = (if vbs.code == 0 { analyser_vbs(&vbs.texte) } else { None }) else {
        details.push("État de la VBS illisible.".into());
        return Constat::nouveau(id, Etat::NonVerifiable, "Pilote ancien présent, mais l'état de la VBS n'a pas pu être lu.", details);
    };
    let hvci = services.contains(&2);
    details.push(match etat_vbs {
        2 => format!("VBS active{}", if hvci { " (Intégrité de la mémoire active)" } else { "" }),
        1 => "VBS activée mais pas encore en cours d'exécution (redémarrage en attente ?)".to_string(),
        _ => "VBS désactivée".to_string(),
    });
    if etat_vbs >= 1 {
        let suite = if installes.is_empty() { "La mise à jour concernée n'est pas encore installée : traitez le pilote avant." } else { "La mise à jour est installée : le prochain redémarrage peut échouer. Traitez le pilote maintenant." };
        details.push(suite.into());
        Constat::nouveau(id, Etat::ARisque, "Poste à risque : ancien pilote PxHlpa64.sys et VBS active.", details)
    } else {
        details.push("Sans VBS, le pilote se charge normalement ; le risque apparaît si la VBS (Intégrité de la mémoire) est activée.".into());
        Constat::nouveau(id, Etat::NonConcerne, "Ancien pilote présent mais VBS désactivée : pas de blocage tant qu'elle reste désactivée.", details)
    }
}

// ------------------------------------------------------------------------------------------ SrtTrail.txt

fn detecter_srttrail(id: &str, systeme: &dyn Systeme) -> Constat {
    let racine = systeme.variable("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let chemin = format!("{}\\System32\\Logfiles\\Srt\\SrtTrail.txt", racine.trim_end_matches('\\'));
    if !systeme.existe(&chemin) {
        return Constat::nouveau(id, Etat::NonVerifiable, "Ce poste démarre : cette fiche concerne un poste qui ne démarre plus, la détection n'est possible qu'après une Réparation automatique.", vec!["Aucun SrtTrail.txt : aucune Réparation automatique n'a laissé de rapport.".into()]);
    }
    let s = systeme.powershell(&format!("Get-Content -LiteralPath '{chemin}' -ErrorAction Stop"));
    let t = s.texte.to_lowercase();
    if s.code == 0 && (t.contains("boot binary is corrupt") || t.contains("binaire de démarrage") && t.contains("corrompu")) {
        return Constat::nouveau(id, Etat::ARisque, "SrtTrail.txt signale un binaire de démarrage récemment mis à jour corrompu.", vec![format!("Rapport : {chemin}")]);
    }
    if s.code == 0 {
        return Constat::nouveau(id, Etat::NonConcerne, "SrtTrail.txt est présent mais ne signale pas de binaire de démarrage corrompu.", vec![format!("Rapport : {chemin}")]);
    }
    Constat::nouveau(id, Etat::NonVerifiable, "SrtTrail.txt est présent mais illisible.", vec![format!("Rapport : {chemin}")])
}

// ------------------------------------------------------------------------------------------ API

/// Lance la détection d'une fiche. Un détecteur inconnu donne « non vérifiable », jamais une erreur.
pub fn detecter(fiche: &Fiche, systeme: &dyn Systeme) -> Constat {
    match fiche.detecteur.as_str() {
        "pxhlpa64" => detecter_pxhlpa64(&fiche.id, systeme),
        "srttrail" => detecter_srttrail(&fiche.id, systeme),
        autre => Constat::nouveau(&fiche.id, Etat::NonVerifiable, &format!("Détecteur « {autre} » inconnu."), vec![]),
    }
}

pub fn detecter_tout(systeme: &dyn Systeme) -> Vec<Constat> {
    charger().iter().map(|f| detecter(f, systeme)).collect()
}

/// Texte exportable pour un ticket.
pub fn formater_rapport(fiches: &[Fiche], constats: &[Constat]) -> String {
    let mut s = String::from("Fixit - analyse des problèmes connus\n");
    for f in fiches {
        let Some(c) = constats.iter().find(|c| c.id == f.id) else { continue };
        let etat = match c.etat {
            Etat::ARisque => "À RISQUE",
            Etat::NonConcerne => "non concerné",
            Etat::Corrige => "corrigé",
            Etat::NonVerifiable => "non vérifiable",
        };
        let statut = match f.statut {
            StatutFiche::Confirme => "confirmé par Microsoft".to_string(),
            StatutFiche::NonConfirme => "non confirmé".to_string(),
            StatutFiche::Resolu => format!("résolu par {}", f.resolu_par.clone().unwrap_or_default()),
        };
        s.push_str(&format!("\n[{etat}] {} ({statut}, {})\n  {}\n", f.titre, f.date_statut, c.resume));
        for d in &c.details {
            s.push_str(&format!("  - {d}\n"));
        }
    }
    s
}

// ------------------------------------------------------------------------------------------ corrections

const LOGICIELS: &str = "Photoshop Elements|Roxio|Corel|Sonic|Adobe Premiere Elements|Nero";

/// Actions de correction citées par les fiches (ajoutées au catalogue).
pub fn actions_de_correction() -> Vec<Action> {
    let chemin = "Join-Path $env:SystemRoot 'System32\\drivers\\PxHlpa64.sys'";
    vec![
        Action::nouvelle(
            "pxhlpa64.identifier-logiciel", Famille::Outils, "Problèmes connus", "PxHlpa64.sys : identifier le logiciel concerné", "Affiche la version du pilote et les logiciels de gravure installés susceptibles de l'avoir déposé.", Risque::Lecture,
            vec![
                Commande::ps(
                    "Version du pilote et logiciels installés",
                    &format!(
                        r#"$p = {chemin}; if (Test-Path -LiteralPath $p) {{ Write-Host ('Pilote : ' + $p); Write-Host ('Version : ' + (Get-Item -LiteralPath $p).VersionInfo.FileVersion) }} else {{ Write-Host 'Pilote PxHlpa64.sys absent.' }}; $cles = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'; $l = Get-ItemProperty $cles -ErrorAction SilentlyContinue | Where-Object {{ $_.DisplayName -match '{LOGICIELS}' }} | Select-Object DisplayName, DisplayVersion, Publisher; if ($l) {{ Write-Host 'Logiciels susceptibles d''avoir installé le pilote :'; $l | Format-Table -AutoSize | Out-String -Width 200 | Write-Host }} else {{ Write-Host 'Aucun logiciel de gravure connu trouvé dans les applications installées.' }}"#
                    ),
                ),
                Commande::lancer("Ouverture de Applications installées", "ms-settings:appsfeatures", &[]).tolere(),
            ],
        ),
        Action::nouvelle(
            "pxhlpa64.neutraliser", Famille::Outils, "Problèmes connus", "PxHlpa64.sys : renommer le pilote en .old", "Renomme PxHlpa64.sys en PxHlpa64.sys.old, seulement si sa version est 3.1.16 ou antérieure.", Risque::Eleve,
            vec![Commande::ps(
                "Renommage du pilote",
                &format!(
                    r#"$p = {chemin}; if (-not (Test-Path -LiteralPath $p)) {{ Write-Host 'Pilote absent : rien à faire.'; exit 0 }}; $txt = ((Get-Item -LiteralPath $p).VersionInfo.FileVersion -split '[ (]')[0]; try {{ $v = [version]$txt }} catch {{ Write-Host ('Version illisible : ' + $txt + ' : action annulée.'); exit 1 }}; if ($v -ge [version]'3.1.17') {{ Write-Host ('Version ' + $v + ' (3.1.17 ou plus) : non concerné, rien à faire.'); exit 0 }}; if (Test-Path -LiteralPath ($p + '.old')) {{ Write-Host 'PxHlpa64.sys.old existe déjà : action annulée pour ne rien écraser.'; exit 1 }}; Rename-Item -LiteralPath $p -NewName 'PxHlpa64.sys.old' -ErrorAction Stop; Write-Host 'PxHlpa64.sys renommé en PxHlpa64.sys.old.'"#
                ),
            )],
        )
        .avertit("Le pilote est renommé en PxHlpa64.sys.old : le logiciel de gravure qui en dépend ne fonctionnera plus. Préférez d'abord mettre à jour ou désinstaller ce logiciel (bouton « Identifier le logiciel »). C'est le contournement indiqué par Microsoft. Retour arrière : « Remettre le pilote en place ».")
        .avec_point_restauration(),
        Action::nouvelle(
            "pxhlpa64.annuler", Famille::Outils, "Problèmes connus", "PxHlpa64.sys : remettre le pilote en place", "Renomme PxHlpa64.sys.old en PxHlpa64.sys (retour arrière).", Risque::Moyen,
            vec![Commande::ps(
                "Remise en place du pilote",
                &format!(
                    r#"$p = {chemin}; $o = $p + '.old'; if (-not (Test-Path -LiteralPath $o)) {{ Write-Host 'PxHlpa64.sys.old introuvable : rien à remettre.'; exit 1 }}; if (Test-Path -LiteralPath $p) {{ Write-Host 'PxHlpa64.sys existe déjà : action annulée.'; exit 1 }}; Rename-Item -LiteralPath $o -NewName 'PxHlpa64.sys' -ErrorAction Stop; Write-Host 'PxHlpa64.sys remis en place.'"#
                ),
            )],
        )
        .avertit("Si la VBS (Intégrité de la mémoire) est active et que le pilote est en version 3.1.16 ou antérieure, le poste risque de ne plus démarrer après la mise à jour concernée."),
        Action::nouvelle(
            "demarrage0xc0000001.lire-srttrail", Famille::Outils, "Problèmes connus", "Réparation automatique : lire SrtTrail.txt", "Affiche le dernier rapport de la Réparation automatique de Windows.", Risque::Lecture,
            vec![Commande::ps("Lecture de SrtTrail.txt", "$f = Join-Path $env:SystemRoot 'System32\\Logfiles\\Srt\\SrtTrail.txt'; if (Test-Path -LiteralPath $f) { Get-Content -LiteralPath $f } else { Write-Host 'Aucun SrtTrail.txt : aucune Réparation automatique n''a laissé de rapport.' }")],
        ),
        Action::nouvelle(
            "demarrage0xc0000001.mises-a-jour-recentes", Famille::Outils, "Problèmes connus", "Lister les mises à jour installées récemment", "Les dix dernières mises à jour installées (Get-HotFix).", Risque::Lecture,
            vec![Commande::ps("Dernières mises à jour", "Get-HotFix | Sort-Object InstalledOn -Descending | Select-Object -First 10 HotFixID, Description, InstalledOn | Format-Table -AutoSize | Out-String -Width 200 | Write-Host")],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systeme::{Sortie, SystemeSimule};
    use std::collections::HashSet;

    const PILOTE: &str = "C:\\Windows\\System32\\drivers\\PxHlpa64.sys";

    fn fiche(id: &str) -> Fiche {
        charger().into_iter().find(|f| f.id == id).unwrap()
    }

    fn base() -> SystemeSimule {
        SystemeSimule::new().avec_variable("SystemRoot", "C:\\Windows")
    }

    #[test]
    fn catalogue_embarque_valide() {
        let f = charger();
        assert!(f.len() >= 2);
        let ids: HashSet<&str> = f.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids.len(), f.len(), "identifiants uniques");
        for x in &f {
            assert!(!x.sources.is_empty(), "{} sans source", x.id);
            for s in &x.sources {
                assert!(s.url.starts_with("https://") && !s.consulte_le.is_empty(), "{}", x.id);
            }
            assert!(!x.cause.is_empty() && !x.retour_arriere.is_empty() && !x.statut_detail.is_empty(), "{}", x.id);
            assert!(!x.corrections.is_empty(), "{}", x.id);
            for c in &x.corrections {
                assert!(crate::catalogue::trouver(&c.action_id).is_some(), "{} : action {} absente du catalogue", x.id, c.action_id);
            }
            if x.statut == StatutFiche::Resolu {
                assert!(x.resolu_par.is_some(), "{} résolue sans KB", x.id);
            }
            if let Some(sc) = &x.script_secours {
                assert!(crate::secours::generer(sc).is_some(), "{} : script de secours {sc} inconnu", x.id);
            }
            assert_ne!(detecter(x, &SystemeSimule::new()).resume, format!("Détecteur « {} » inconnu.", x.detecteur), "{}", x.id);
        }
    }

    #[test]
    fn premiere_fiche_confirmee_et_seconde_non_confirmee() {
        assert_eq!(fiche("pxhlpa64-vbs").statut, StatutFiche::Confirme);
        assert_eq!(fiche("demarrage-0xc0000001").statut, StatutFiche::NonConfirme);
    }

    #[test]
    fn versions() {
        assert_eq!(analyser_version("3.1.16.0"), Some(vec![3, 1, 16, 0]));
        assert_eq!(analyser_version("3.1.16 (win7_rtm.090713-1255)"), Some(vec![3, 1, 16]));
        assert_eq!(analyser_version("illisible"), None);
        assert!(version_inferieure(&[3, 1, 16, 0], &SEUIL_PXHLPA64));
        assert!(!version_inferieure(&[3, 1, 17], &SEUIL_PXHLPA64));
        assert!(!version_inferieure(&[3, 1, 17, 5], &SEUIL_PXHLPA64));
        assert!(!version_inferieure(&[3, 2], &SEUIL_PXHLPA64));
        assert!(version_inferieure(&[2, 9, 99], &SEUIL_PXHLPA64));
    }

    #[test]
    fn vbs() {
        assert_eq!(analyser_vbs("vbs=2 services=1,2"), Some((2, vec![1, 2])));
        assert_eq!(analyser_vbs("vbs=0 services="), Some((0, vec![])));
        assert_eq!(analyser_vbs("n'importe quoi"), None);
    }

    #[test]
    fn pilote_absent_non_concerne() {
        let c = detecter(&fiche("pxhlpa64-vbs"), &base());
        assert_eq!(c.etat, Etat::NonConcerne);
    }

    #[test]
    fn pilote_neutralise_corrige() {
        let s = base().avec_fichier(&format!("{PILOTE}.old"));
        assert_eq!(detecter(&fiche("pxhlpa64-vbs"), &s).etat, Etat::Corrige);
    }

    #[test]
    fn pilote_recent_non_concerne() {
        let s = base().avec_fichier(PILOTE).repond("FileVersion", Sortie::ok("3.1.17.0"));
        assert_eq!(detecter(&fiche("pxhlpa64-vbs"), &s).etat, Etat::NonConcerne);
    }

    #[test]
    fn pilote_ancien_et_vbs_active_a_risque() {
        let s = base()
            .avec_fichier(PILOTE)
            .repond("FileVersion", Sortie::ok("3.1.16.0"))
            .repond("Get-HotFix", Sortie::ok("KB5132061\n"))
            .repond("Win32_DeviceGuard", Sortie::ok("vbs=2 services=1,2"));
        let c = detecter(&fiche("pxhlpa64-vbs"), &s);
        assert_eq!(c.etat, Etat::ARisque);
        let t = c.details.join("\n");
        assert!(t.contains("3.1.16") && t.contains("KB5132061") && t.contains("Intégrité de la mémoire"), "{t}");
    }

    #[test]
    fn pilote_ancien_sans_vbs_non_concerne_pour_l_instant() {
        let s = base()
            .avec_fichier(PILOTE)
            .repond("FileVersion", Sortie::ok("3.1.16.0"))
            .repond("Get-HotFix", Sortie::ok(""))
            .repond("Win32_DeviceGuard", Sortie::ok("vbs=0 services="));
        let c = detecter(&fiche("pxhlpa64-vbs"), &s);
        assert_eq!(c.etat, Etat::NonConcerne);
        assert!(c.details.iter().any(|d| d.contains("VBS désactivée")));
    }

    #[test]
    fn pilote_ancien_vbs_illisible_non_verifiable() {
        let s = base().avec_fichier(PILOTE).repond("FileVersion", Sortie::ok("3.1.16.0")).repond("Get-HotFix", Sortie::ok("")).repond("Win32_DeviceGuard", Sortie::echec(1, "erreur"));
        assert_eq!(detecter(&fiche("pxhlpa64-vbs"), &s).etat, Etat::NonVerifiable);
    }

    #[test]
    fn pilote_present_version_illisible_non_verifiable() {
        let s = base().avec_fichier(PILOTE).repond("FileVersion", Sortie::echec(1, "accès refusé"));
        assert_eq!(detecter(&fiche("pxhlpa64-vbs"), &s).etat, Etat::NonVerifiable);
    }

    #[test]
    fn srttrail() {
        let f = fiche("demarrage-0xc0000001");
        assert_eq!(detecter(&f, &base()).etat, Etat::NonVerifiable, "poste qui démarre");
        let chemin = "C:\\Windows\\System32\\Logfiles\\Srt\\SrtTrail.txt";
        let s = base().avec_fichier(chemin).repond("SrtTrail", Sortie::ok("Root cause found:\nA recently serviced boot binary is corrupt.\nRepair action: System files integrity check and repair"));
        assert_eq!(detecter(&f, &s).etat, Etat::ARisque);
        let s2 = base().avec_fichier(chemin).repond("SrtTrail", Sortie::ok("Root cause found: Unspecified changes to system configuration"));
        assert_eq!(detecter(&f, &s2).etat, Etat::NonConcerne);
    }

    #[test]
    fn detection_de_tout_et_rapport() {
        let s = base();
        let c = detecter_tout(&s);
        assert_eq!(c.len(), charger().len());
        let r = formater_rapport(&charger(), &c);
        assert!(r.contains("PxHlpa64") && r.contains("confirmé par Microsoft") && r.contains("non confirmé"));
    }

    #[test]
    fn la_detection_ne_lance_que_des_lectures() {
        let s = base().avec_fichier(PILOTE).repond("FileVersion", Sortie::ok("3.1.16.0")).repond("Get-HotFix", Sortie::ok("")).repond("Win32_DeviceGuard", Sortie::ok("vbs=2 services=1"));
        let _ = detecter_tout(&s);
        for appel in s.appels.lock().unwrap().iter() {
            for interdit in ["Rename-Item", "Remove-Item", "reg add", "sc config", "ren ", "del "] {
                assert!(!appel.contains(interdit), "la détection lance une commande qui modifie : {appel}");
            }
        }
    }

    #[test]
    fn neutraliser_verifie_la_version_et_ne_fait_pas_de_remplacement() {
        let a = crate::catalogue::trouver("pxhlpa64.neutraliser").unwrap();
        assert_eq!(a.risque, Risque::Eleve);
        assert!(a.point_restauration);
        let t = serde_json::to_string(&a.commandes).unwrap();
        assert!(t.contains("3.1.17") && t.contains(".old") && t.contains("existe déjà"));
        assert!(!t.contains("Remove-Item") && !t.contains("-Force"));
    }
}
