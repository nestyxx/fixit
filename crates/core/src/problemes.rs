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
pub struct ScriptSecours {
    pub id: String,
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
    /// Mises à jour à l'origine du problème (KB).
    pub kb_declencheur: Vec<String>,
    /// Mises à jour qui corrigent le problème (KB), quand Microsoft les a publiées.
    #[serde(default)]
    pub kb_correctif: Vec<String>,
    /// Identifiant du détecteur (fonction de ce module).
    pub detecteur: String,
    pub corrections: Vec<Correction>,
    pub retour_arriere: String,
    /// Scripts de secours pour WinRE (voir `secours`).
    #[serde(default)]
    pub scripts_secours: Vec<ScriptSecours>,
    pub statut: StatutFiche,
    pub resolu_par: Option<String>,
    pub statut_detail: String,
    pub date_statut: String,
    pub sources: Vec<Source>,
    pub ajoute_le: String,
    pub version_fixit: String,
}

/// Détecteurs que `detecter` sait appeler (un pack externe ne peut en citer d'autres).
pub const DETECTEURS: [&str; 8] = ["pxhlpa64", "srttrail", "demarrage", "kb", "usb-code10", "canal-securise", "wu-0x800f0922", "secureboot"];

/// Fiches embarquées dans l'exécutable.
pub fn charger_embarquees() -> Vec<Fiche> {
    serde_json::from_str(DONNEES).expect("data/problemes-connus.json invalide")
}

/// D'où viennent les fiches affichées ?
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OrigineFiches {
    /// Les fiches intégrées à cette version de Fixit.
    Embarquees,
    /// Un pack externe valide (`problemes-connus.json` à côté de Fixit.exe ou dans `C:\ProgramData\Fixit`).
    Externe { chemin: String, nombre: usize },
    /// Un pack externe a été trouvé mais refusé : les fiches intégrées sont utilisées.
    Refusee { chemin: String, raison: String },
}

/// Nom du pack de fiches facultatif.
pub const NOM_PACK_FICHES: &str = "problemes-connus.json";

/// Dossiers où chercher un pack externe (premier trouvé gagne) : variable `FIXIT_DONNEES_DIR` (essais), dossier de
/// `Fixit.exe`, puis `%ProgramData%\Fixit`.
pub fn dossiers_packs_externes() -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = std::env::var_os("FIXIT_DONNEES_DIR") {
        v.push(std::path::PathBuf::from(d));
    }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        v.push(d);
    }
    if let Some(pd) = std::env::var_os("ProgramData") {
        v.push(std::path::PathBuf::from(pd).join("Fixit"));
    }
    v
}

/// Contrôle un pack de fiches : mêmes règles que le test du catalogue embarqué. Un pack refusé ne change rien.
pub fn valider_pack(fiches: &[Fiche]) -> Result<(), String> {
    if fiches.is_empty() {
        return Err("le pack ne contient aucune fiche".into());
    }
    let actions: std::collections::HashSet<String> = crate::catalogue::toutes_les_actions().into_iter().map(|a| a.id).collect();
    let mut ids = std::collections::HashSet::new();
    for f in fiches {
        if f.id.trim().is_empty() || !ids.insert(f.id.clone()) {
            return Err(format!("identifiant vide ou en double : « {} »", f.id));
        }
        if f.titre.trim().is_empty() || f.cause.trim().is_empty() || f.retour_arriere.trim().is_empty() || f.statut_detail.trim().is_empty() {
            return Err(format!("{} : titre, cause, retour arrière ou statut incomplet", f.id));
        }
        if f.sources.is_empty() || f.sources.iter().any(|s| !s.url.starts_with("https://") || s.consulte_le.is_empty()) {
            return Err(format!("{} : source absente, sans https ou sans date de consultation", f.id));
        }
        if !DETECTEURS.contains(&f.detecteur.as_str()) {
            return Err(format!("{} : détecteur inconnu « {} »", f.id, f.detecteur));
        }
        for kb in f.kb_declencheur.iter().chain(f.kb_correctif.iter()) {
            if !(kb.starts_with("KB") && kb.len() >= 8 && kb[2..].chars().all(|c| c.is_ascii_digit())) {
                return Err(format!("{} : numéro de KB invalide « {kb} »", f.id));
            }
        }
        if f.corrections.is_empty() {
            return Err(format!("{} : aucune correction ni outil de lecture", f.id));
        }
        for c in &f.corrections {
            if !actions.contains(&c.action_id) {
                return Err(format!("{} : action « {} » absente du catalogue de cette version de Fixit", f.id, c.action_id));
            }
        }
        if f.statut == StatutFiche::Resolu && f.resolu_par.as_deref().unwrap_or("").is_empty() {
            return Err(format!("{} : fiche résolue sans « resolu_par »", f.id));
        }
    }
    Ok(())
}

/// Cherche un pack dans `dossiers` ; sinon les fiches embarquées. Ne plante jamais : un pack illisible est refusé avec sa raison.
pub fn charger_depuis(dossiers: &[std::path::PathBuf]) -> (Vec<Fiche>, OrigineFiches) {
    for d in dossiers {
        let chemin = d.join(NOM_PACK_FICHES);
        if !chemin.is_file() {
            continue;
        }
        let affiche = chemin.display().to_string();
        let essai = std::fs::read_to_string(&chemin)
            .map_err(|e| format!("lecture impossible : {e}"))
            .and_then(|t| serde_json::from_str::<Vec<Fiche>>(t.trim_start_matches('\u{feff}')).map_err(|e| format!("JSON invalide : {e}")))
            .and_then(|f| valider_pack(&f).map(|_| f));
        return match essai {
            Ok(f) => {
                let n = f.len();
                (f, OrigineFiches::Externe { chemin: affiche, nombre: n })
            }
            Err(raison) => (charger_embarquees(), OrigineFiches::Refusee { chemin: affiche, raison }),
        };
    }
    (charger_embarquees(), OrigineFiches::Embarquees)
}

/// Fiches à utiliser : pack externe valide s'il existe, sinon fiches embarquées. Les tests ne lisent jamais le disque.
pub fn charger_avec_origine() -> (Vec<Fiche>, OrigineFiches) {
    if cfg!(test) {
        return (charger_embarquees(), OrigineFiches::Embarquees);
    }
    charger_depuis(&dossiers_packs_externes())
}

pub fn charger() -> Vec<Fiche> {
    charger_avec_origine().0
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

// ------------------------------------------------------------------------------------------ démarrage (fiche unifiée)

/// PxHlpa64.sys d'abord (cause confirmée par Microsoft), puis SrtTrail.txt (procédure générique).
fn detecter_demarrage(id: &str, systeme: &dyn Systeme) -> Constat {
    let pilote = detecter_pxhlpa64(id, systeme);
    if matches!(pilote.etat, Etat::ARisque | Etat::Corrige) {
        return pilote;
    }
    let srt = detecter_srttrail(id, systeme);
    if srt.etat == Etat::ARisque {
        return srt;
    }
    let mut details = pilote.details.clone();
    details.push(format!("PxHlpa64.sys : {}", pilote.resume));
    details.push(format!("SrtTrail.txt : {}", srt.resume));
    details.extend(srt.details);
    let etat = if pilote.etat == Etat::NonConcerne { Etat::NonConcerne } else { Etat::NonVerifiable };
    Constat::nouveau(id, etat, "Aucun signe de ce problème sur ce poste (pilote PxHlpa64.sys et rapport de Réparation automatique).", details)
}

// ------------------------------------------------------------------------------------------ KB

/// Détecteur générique : compare les mises à jour installées (Get-HotFix) à la KB d'origine et à la KB de correction de la fiche.
fn detecter_kb(fiche: &Fiche, systeme: &dyn Systeme) -> Constat {
    let id = &fiche.id;
    let toutes: Vec<&String> = fiche.kb_declencheur.iter().chain(fiche.kb_correctif.iter()).collect();
    if toutes.is_empty() {
        return Constat::nouveau(id, Etat::NonVerifiable, "Cette fiche n'a pas de KB à rechercher.", vec![]);
    }
    let liste = toutes.iter().map(|k| format!("'{k}'")).collect::<Vec<_>>().join(",");
    let r = systeme.powershell(&format!("Get-HotFix -ErrorAction SilentlyContinue | Where-Object {{ @({liste}) -contains $_.HotFixID }} | ForEach-Object {{ $_.HotFixID }}"));
    if r.code != 0 {
        return Constat::nouveau(id, Etat::NonVerifiable, "La liste des mises à jour installées est illisible.", vec![]);
    }
    let installees: Vec<String> = r.texte.split_whitespace().filter(|k| k.starts_with("KB")).map(String::from).collect();
    let a_l_origine: Vec<&String> = fiche.kb_declencheur.iter().filter(|k| installees.contains(k)).collect();
    let correctifs: Vec<&String> = fiche.kb_correctif.iter().filter(|k| installees.contains(k)).collect();
    let mut details = vec![format!("KB recherchées : {}", toutes.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", "))];
    details.push(if installees.is_empty() { "Aucune n'est installée.".to_string() } else { format!("Installée(s) : {}", installees.join(", ")) });
    if !correctifs.is_empty() {
        return Constat::nouveau(id, Etat::Corrige, "Le correctif de Microsoft est installé.", details);
    }
    if !a_l_origine.is_empty() {
        if fiche.kb_correctif.is_empty() {
            return Constat::nouveau(id, Etat::ARisque, "La mise à jour à l'origine du problème est installée ; Microsoft n'a pas encore publié de correctif.", details);
        }
        details.push("Un cumul plus récent contient aussi le correctif : lancez la recherche de mises à jour.".into());
        return Constat::nouveau(id, Etat::ARisque, "La mise à jour à l'origine du problème est installée et le correctif ne l'est pas : installez les mises à jour.", details);
    }
    Constat::nouveau(id, Etat::NonConcerne, "La mise à jour à l'origine du problème n'est pas installée : poste probablement non concerné.", details)
}

/// Périphériques en erreur « Code 10 » (USB audio) : constat direct, indépendant des KB.
fn detecter_usb_code10(fiche: &Fiche, systeme: &dyn Systeme) -> Constat {
    let r = systeme.powershell("Get-PnpDevice -PresentOnly -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Error' } | ForEach-Object { $c = (Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName DEVPKEY_Device_ProblemCode -ErrorAction SilentlyContinue).Data; \"$($_.FriendlyName) | code $c | $($_.Class)\" }");
    let base = detecter_kb(fiche, systeme);
    if r.code != 0 {
        return base;
    }
    let lignes: Vec<String> = r.texte.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let code10: Vec<&String> = lignes.iter().filter(|l| l.contains("| code 10 |")).collect();
    if code10.is_empty() {
        return base;
    }
    let mut details: Vec<String> = code10.iter().map(|l| format!("Périphérique : {l}")).collect();
    details.extend(base.details);
    Constat::nouveau(&fiche.id, Etat::ARisque, "Un périphérique est en erreur « Code 10 » (ne peut pas démarrer).", details)
}

/// Relation d'approbation avec le domaine (Test-ComputerSecureChannel), seulement sur un poste de domaine.
fn detecter_canal_securise(fiche: &Fiche, systeme: &dyn Systeme) -> Constat {
    let dom = systeme.powershell("(Get-CimInstance Win32_ComputerSystem).PartOfDomain");
    if dom.code != 0 || !dom.texte.trim().eq_ignore_ascii_case("true") {
        return Constat::nouveau(&fiche.id, Etat::NonConcerne, "Poste hors domaine : cette fiche ne s'applique pas.", vec![]);
    }
    let t = systeme.powershell("Test-ComputerSecureChannel -ErrorAction Stop");
    let ok = t.texte.trim().eq_ignore_ascii_case("true");
    if t.code == 0 && ok {
        return Constat::nouveau(&fiche.id, Etat::NonConcerne, "La relation d'approbation avec le domaine est valide.", vec![]);
    }
    let mut c = detecter_kb(fiche, systeme);
    c.etat = Etat::ARisque;
    c.resume = "La relation d'approbation avec le domaine est rompue (ou illisible).".into();
    c
}

/// Échecs de Windows Update 0x800f0922 dans le journal (lecture seule).
fn detecter_wu_0x800f0922(fiche: &Fiche, systeme: &dyn Systeme) -> Constat {
    let r = systeme.powershell("Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-WindowsUpdateClient'; Id=20} -MaxEvents 200 -ErrorAction SilentlyContinue | Where-Object { $_.Message -match '0x800f0922' } | Select-Object -First 3 | ForEach-Object { $_.TimeCreated.ToString('dd/MM/yyyy HH:mm') + ' ' + ($_.Message -split \"`n\")[0] }; exit 0");
    // Un journal vide (effacé, poste neuf) n'est pas une erreur : « aucun événement » fait échouer Get-WinEvent.
    if r.code != 0 {
        return Constat::nouveau(&fiche.id, Etat::NonVerifiable, "Le journal Windows Update est illisible.", vec![]);
    }
    let lignes: Vec<String> = r.texte.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let base = detecter_kb(fiche, systeme);
    if lignes.is_empty() {
        return Constat::nouveau(&fiche.id, if base.etat == Etat::Corrige { Etat::Corrige } else { Etat::NonConcerne }, "Aucun échec 0x800f0922 dans le journal Windows Update.", base.details);
    }
    if base.etat == Etat::Corrige {
        return Constat::nouveau(&fiche.id, Etat::Corrige, "Des échecs 0x800f0922 ont eu lieu, mais le correctif est installé.", lignes);
    }
    Constat::nouveau(&fiche.id, Etat::ARisque, "Windows Update a échoué avec l'erreur 0x800f0922 (partition EFI saturée ?).", lignes)
}

/// Lecture seule de Secure Boot : état, certificats de 2023 dans les variables `db` et `KEK`, statut de déploiement.
pub const SCRIPT_SECUREBOOT: &str = r#"try { $sb = [bool](Confirm-SecureBootUEFI -ErrorAction Stop) } catch { Write-Output 'sb=NA'; exit 0 }; if (-not $sb) { Write-Output 'sb=False'; exit 0 }; try { $db = [Text.Encoding]::ASCII.GetString((Get-SecureBootUEFI -Name db -ErrorAction Stop).Bytes); $kek = [Text.Encoding]::ASCII.GetString((Get-SecureBootUEFI -Name KEK -ErrorAction Stop).Bytes) } catch { Write-Output 'sb=ILLISIBLE'; exit 0 }; $s = Get-ItemProperty -LiteralPath 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\Servicing' -ErrorAction SilentlyContinue; 'sb={0};db2023={1};kek2023={2};statut={3}' -f $sb, ($db -match 'Windows UEFI CA 2023'), ($kek -match 'Microsoft Corporation KEK 2K CA 2023'), $s.UEFICA2023Status; exit 0"#;

/// Lit « sb=…;db2023=…;kek2023=…;statut=… ». `None` si le texte n'a pas ce format.
fn lire_cles(texte: &str) -> Option<std::collections::HashMap<String, String>> {
    let ligne = texte.lines().map(str::trim).find(|l| l.starts_with("sb="))?;
    Some(ligne.split(';').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect())
}

/// Certificats Secure Boot de 2011 : le poste démarre, mais sans les certificats de 2023 il ne reçoit plus les correctifs de démarrage.
fn detecter_secureboot(fiche: &Fiche, systeme: &dyn Systeme) -> Constat {
    let r = systeme.powershell(SCRIPT_SECUREBOOT);
    let Some(m) = (r.code == 0).then(|| lire_cles(&r.texte)).flatten() else {
        return Constat::nouveau(&fiche.id, Etat::NonVerifiable, "L'état de Secure Boot est illisible.", vec![]);
    };
    match m.get("sb").map(String::as_str) {
        Some("NA") => return Constat::nouveau(&fiche.id, Etat::NonConcerne, "Pas de Secure Boot lisible : BIOS hérité (non UEFI) ou accès refusé.", vec![]),
        Some("ILLISIBLE") => return Constat::nouveau(&fiche.id, Etat::NonVerifiable, "Les certificats Secure Boot du micrologiciel sont illisibles.", vec![]),
        Some("False") => return Constat::nouveau(&fiche.id, Etat::NonConcerne, "Secure Boot est désactivé : l'expiration des certificats ne s'applique pas tant qu'il le reste (Windows 11 le demande normalement activé).", vec![]),
        _ => {}
    }
    let vrai = |k: &str| m.get(k).map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(false);
    let statut = m.get("statut").filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| "non renseigné".into());
    let details = vec![
        format!("Windows UEFI CA 2023 dans la base db : {}", if vrai("db2023") { "présent" } else { "absent" }),
        format!("Microsoft KEK 2K CA 2023 dans KEK : {}", if vrai("kek2023") { "présent" } else { "absent" }),
        format!("Statut de déploiement Windows (UEFICA2023Status) : {statut}"),
    ];
    if vrai("db2023") && vrai("kek2023") {
        return Constat::nouveau(&fiche.id, Etat::Corrige, "Les certificats Secure Boot de 2023 sont installés dans le micrologiciel.", details);
    }
    Constat::nouveau(&fiche.id, Etat::ARisque, "Les certificats de 2023 ne sont pas (tous) installés : le poste démarre, mais ne reçoit plus les correctifs de démarrage. Installez les mises à jour Windows et la mise à jour du BIOS du constructeur.", details)
}

// ------------------------------------------------------------------------------------------ API

/// Lance la détection d'une fiche. Un détecteur inconnu donne « non vérifiable », jamais une erreur.
pub fn detecter(fiche: &Fiche, systeme: &dyn Systeme) -> Constat {
    match fiche.detecteur.as_str() {
        "pxhlpa64" => detecter_pxhlpa64(&fiche.id, systeme),
        "srttrail" => detecter_srttrail(&fiche.id, systeme),
        "demarrage" => detecter_demarrage(&fiche.id, systeme),
        "kb" => detecter_kb(fiche, systeme),
        "usb-code10" => detecter_usb_code10(fiche, systeme),
        "canal-securise" => detecter_canal_securise(fiche, systeme),
        "wu-0x800f0922" => detecter_wu_0x800f0922(fiche, systeme),
        "secureboot" => detecter_secureboot(fiche, systeme),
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
        Action::nouvelle(
            "connus.explorateur-relancer", Famille::Outils, "Problèmes connus", "Relancer l'explorateur (écran noir après connexion)", "Lance explorer.exe, comme « Exécuter une nouvelle tâche » du Gestionnaire des tâches.", Risque::Faible,
            vec![Commande::lancer("Lancement de explorer.exe", "explorer.exe", &[])],
        ),
        Action::nouvelle(
            "connus.peripheriques-en-erreur", Famille::Outils, "Problèmes connus", "Lister les périphériques en erreur (Code 10…)", "Périphériques présents dont l'état est « Erreur », avec leur code de problème.", Risque::Lecture,
            vec![Commande::ps("Périphériques en erreur", "$l = Get-PnpDevice -PresentOnly -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Error' }; if (-not $l) { Write-Host 'Aucun périphérique en erreur.' } else { $l | ForEach-Object { $c = (Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName DEVPKEY_Device_ProblemCode -ErrorAction SilentlyContinue).Data; Write-Host ($_.FriendlyName + ' | code ' + $c + ' | ' + $_.Class + ' | ' + $_.InstanceId) } }")],
        ),
        Action::nouvelle(
            "connus.esp-reserve-desactiver", Famille::Outils, "Problèmes connus", "Erreur 0x800f0922 : désactiver la réserve de la partition EFI", "Contournement publié par Microsoft : EspPaddingPercent = 0 dans HKLM\\SYSTEM\\CurrentControlSet\\Control\\Bfsvc, puis redémarrage et nouvelle tentative.", Risque::Moyen,
            vec![Commande::exe("EspPaddingPercent = 0", "reg", &["add", "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Bfsvc", "/v", "EspPaddingPercent", "/t", "REG_DWORD", "/d", "0", "/f"])],
        )
        .avertit("Modifie le registre (contournement indiqué par Microsoft pour une partition EFI presque pleine). Redémarrez ensuite et relancez la mise à jour. Retour arrière : « Rétablir la réserve de la partition EFI ».")
        .avec_point_restauration(),
        Action::nouvelle(
            "connus.esp-reserve-retablir", Famille::Outils, "Problèmes connus", "Rétablir la réserve de la partition EFI (retour arrière)", "Supprime la valeur EspPaddingPercent ajoutée par le contournement.", Risque::Faible,
            vec![Commande::exe("Suppression de EspPaddingPercent", "reg", &["delete", "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Bfsvc", "/v", "EspPaddingPercent", "/f"]).tolere()],
        ),
        Action::nouvelle(
            "connus.canal-securise-tester", Famille::Outils, "Problèmes connus", "Domaine : tester la relation d'approbation du poste", "Test-ComputerSecureChannel (lecture seule, poste de domaine).", Risque::Lecture,
            vec![Commande::ps("Test du canal sécurisé", "if (-not (Get-CimInstance Win32_ComputerSystem).PartOfDomain) { Write-Host 'Poste hors domaine : sans objet.' } else { $r = Test-ComputerSecureChannel -ErrorAction SilentlyContinue; Write-Host ('Canal sécurisé valide : ' + $r); if (-not $r) { Write-Host 'Réparation (à lancer à la main avec un compte du domaine) : Test-ComputerSecureChannel -Repair -Credential (Get-Credential)' } }")],
        ),
        Action::nouvelle(
            "connus.rdp-protection-admin-lire", Famille::Outils, "Problèmes connus", "Bureau à distance : lire la stratégie de protection de l'administrateur", "Affiche la valeur TypeOfAdminApprovalMode de la stratégie UAC (lecture seule).", Risque::Lecture,
            vec![Commande::exe("Lecture de la stratégie", "reg", &["query", "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System", "/v", "TypeOfAdminApprovalMode"]).tolere(), Commande::info("Si la valeur est absente, aucune stratégie n'est posée sur ce poste. Désactiver la protection de l'administrateur se fait par Intune ou stratégie de groupe, pas depuis Fixit.")],
        ),
        Action::nouvelle(
            "connus.pst-onedrive-chercher", Famille::Outils, "Problèmes connus", "Outlook : chercher des fichiers .pst dans OneDrive", "Liste les fichiers .pst situés dans le dossier OneDrive (cause de blocages d'Outlook signalée par Microsoft).", Risque::Lecture,
            vec![Commande::ps("Recherche des .pst", "$d = $env:OneDrive; if (-not $d -or -not (Test-Path -LiteralPath $d)) { Write-Host 'Aucun dossier OneDrive sur ce poste.' } else { $l = Get-ChildItem -LiteralPath $d -Filter *.pst -Recurse -Force -ErrorAction SilentlyContinue; if ($l) { $l | ForEach-Object { Write-Host ($_.FullName + ' (' + [math]::Round($_.Length/1MB) + ' Mo)') } } else { Write-Host 'Aucun fichier .pst dans OneDrive.' } }")],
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
            for sc in &x.scripts_secours {
                assert!(crate::secours::generer(&sc.id).is_some(), "{} : script de secours {} inconnu", x.id, sc.id);
            }
            for k in x.kb_declencheur.iter().chain(x.kb_correctif.iter()) {
                assert!(k.starts_with("KB") && k[2..].chars().all(|c| c.is_ascii_digit()), "{} : KB invalide {k}", x.id);
            }
            assert_ne!(detecter(x, &SystemeSimule::new()).resume, format!("Détecteur « {} » inconnu.", x.detecteur), "{}", x.id);
        }
    }

    #[test]
    fn premiere_fiche_confirmee_et_seconde_non_confirmee() {
        assert_eq!(fiche("windows-ne-demarre-plus").statut, StatutFiche::Confirme);
        assert_eq!(fiche("bureau-a-distance-0xc000000d").statut, StatutFiche::Resolu);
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
        let c = detecter(&fiche("windows-ne-demarre-plus"), &base());
        assert_eq!(c.etat, Etat::NonConcerne);
    }

    #[test]
    fn pilote_neutralise_corrige() {
        let s = base().avec_fichier(&format!("{PILOTE}.old"));
        assert_eq!(detecter(&fiche("windows-ne-demarre-plus"), &s).etat, Etat::Corrige);
    }

    #[test]
    fn pilote_recent_non_concerne() {
        let s = base().avec_fichier(PILOTE).repond("FileVersion", Sortie::ok("3.1.17.0"));
        assert_eq!(detecter(&fiche("windows-ne-demarre-plus"), &s).etat, Etat::NonConcerne);
    }

    #[test]
    fn pilote_ancien_et_vbs_active_a_risque() {
        let s = base()
            .avec_fichier(PILOTE)
            .repond("FileVersion", Sortie::ok("3.1.16.0"))
            .repond("Get-HotFix", Sortie::ok("KB5132061\n"))
            .repond("Win32_DeviceGuard", Sortie::ok("vbs=2 services=1,2"));
        let c = detecter(&fiche("windows-ne-demarre-plus"), &s);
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
        let c = detecter(&fiche("windows-ne-demarre-plus"), &s);
        assert_eq!(c.etat, Etat::NonConcerne);
        assert!(c.details.iter().any(|d| d.contains("VBS désactivée")));
    }

    #[test]
    fn pilote_ancien_vbs_illisible_non_verifiable() {
        let s = base().avec_fichier(PILOTE).repond("FileVersion", Sortie::ok("3.1.16.0")).repond("Get-HotFix", Sortie::ok("")).repond("Win32_DeviceGuard", Sortie::echec(1, "erreur"));
        assert_eq!(detecter(&fiche("windows-ne-demarre-plus"), &s).etat, Etat::NonVerifiable);
    }

    #[test]
    fn pilote_present_version_illisible_non_verifiable() {
        let s = base().avec_fichier(PILOTE).repond("FileVersion", Sortie::echec(1, "accès refusé"));
        assert_eq!(detecter(&fiche("windows-ne-demarre-plus"), &s).etat, Etat::NonVerifiable);
    }

    #[test]
    fn srttrail() {
        let mut f = fiche("windows-ne-demarre-plus");
        f.detecteur = "srttrail".into();
        assert_eq!(detecter(&f, &base()).etat, Etat::NonVerifiable, "poste qui démarre");
        let chemin = "C:\\Windows\\System32\\Logfiles\\Srt\\SrtTrail.txt";
        let s = base().avec_fichier(chemin).repond("SrtTrail", Sortie::ok("Root cause found:\nA recently serviced boot binary is corrupt.\nRepair action: System files integrity check and repair"));
        assert_eq!(detecter(&f, &s).etat, Etat::ARisque);
        let s2 = base().avec_fichier(chemin).repond("SrtTrail", Sortie::ok("Root cause found: Unspecified changes to system configuration"));
        assert_eq!(detecter(&f, &s2).etat, Etat::NonConcerne);
    }

    #[test]
    fn fiche_demarrage_unifiee() {
        let f = fiche("windows-ne-demarre-plus");
        assert_eq!(f.detecteur, "demarrage");
        assert_eq!(f.scripts_secours.len(), 2);
        // Poste qui démarre, sans pilote : non concerné.
        assert_eq!(detecter(&f, &base()).etat, Etat::NonConcerne);
        // Pas de pilote mais SrtTrail signale un binaire corrompu : à risque.
        let chemin = r"C:\Windows\System32\Logfiles\Srt\SrtTrail.txt";
        let s = base().avec_fichier(chemin).repond("SrtTrail", Sortie::ok("A recently serviced boot binary is corrupt."));
        assert_eq!(detecter(&f, &s).etat, Etat::ARisque);
    }

    #[test]
    fn detecteur_kb() {
        let f = fiche("ecran-noir-apres-connexion");
        let s = base().repond("Get-HotFix", Sortie::ok("KB5120998 "));
        assert_eq!(detecter(&f, &s).etat, Etat::ARisque);
        let s = base().repond("Get-HotFix", Sortie::ok("KB5120998 KB5127648"));
        assert_eq!(detecter(&f, &s).etat, Etat::Corrige);
        assert_eq!(detecter(&f, &base().repond("Get-HotFix", Sortie::ok(""))).etat, Etat::NonConcerne);
        // Fiche sans correctif publié : à risque tant que la KB d'origine est installée.
        let mut g = f.clone();
        g.kb_correctif.clear();
        let s = base().repond("Get-HotFix", Sortie::ok("KB5120998"));
        assert!(detecter(&g, &s).resume.contains("pas encore publié"));
    }

    #[test]
    fn detecteur_usb_code10() {
        let f = fiche("audio-usb-code-10");
        let s = base().repond("Get-PnpDevice", Sortie::ok("Casque USB | code 10 | MEDIA")).repond("Get-HotFix", Sortie::ok(""));
        let c = detecter(&f, &s);
        assert_eq!(c.etat, Etat::ARisque);
        assert!(c.details[0].contains("Casque USB"));
        let s2 = base().repond("Get-PnpDevice", Sortie::ok("")).repond("Get-HotFix", Sortie::ok(""));
        assert_eq!(detecter(&f, &s2).etat, Etat::NonConcerne);
    }

    #[test]
    fn detecteur_canal_securise_et_wu() {
        let f = fiche("domaine-relation-approbation-rompue");
        assert_eq!(detecter(&f, &base().repond("PartOfDomain", Sortie::ok("False"))).etat, Etat::NonConcerne);
        let s = base().repond("PartOfDomain", Sortie::ok("True")).repond("Test-ComputerSecureChannel", Sortie::ok("False")).repond("Get-HotFix", Sortie::ok(""));
        assert_eq!(detecter(&f, &s).etat, Etat::ARisque);
        let w = fiche("maj-0x800f0922-partition-efi");
        let s = base().repond("Get-WinEvent", Sortie::ok("01/05/2026 10:00 Échec 0x800f0922")).repond("Get-HotFix", Sortie::ok(""));
        assert_eq!(detecter(&w, &s).etat, Etat::ARisque);
        let s = base().repond("Get-WinEvent", Sortie::ok("")).repond("Get-HotFix", Sortie::ok(""));
        assert_eq!(detecter(&w, &s).etat, Etat::NonConcerne);
    }

    #[test]
    fn detection_de_tout_et_rapport() {
        let s = base();
        let c = detecter_tout(&s);
        assert_eq!(c.len(), charger().len());
        let r = formater_rapport(&charger(), &c);
        assert!(r.contains("PxHlpa64") && r.contains("confirmé par Microsoft") && r.contains("résolu par"));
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

    #[test]
    fn detecteur_secureboot() {
        let f = fiche("secure-boot-certificats-2011");
        let avec = |t: &str| detecter(&f, &base().repond("Confirm-SecureBootUEFI", Sortie::ok(t)));
        assert_eq!(avec("sb=True;db2023=True;kek2023=True;statut=Updated").etat, Etat::Corrige);
        let risque = avec("sb=True;db2023=False;kek2023=True;statut=NotStarted");
        assert_eq!(risque.etat, Etat::ARisque);
        assert!(risque.details.iter().any(|d| d.contains("NotStarted")));
        assert!(risque.details.iter().any(|d| d.contains("db : absent")));
        assert_eq!(avec("sb=False;db2023=False;kek2023=False;statut=").etat, Etat::NonConcerne, "Secure Boot désactivé");
        assert_eq!(avec("sb=NA").etat, Etat::NonConcerne, "BIOS hérité");
        assert_eq!(avec("sb=ILLISIBLE").etat, Etat::NonVerifiable);
        assert_eq!(avec("n'importe quoi").etat, Etat::NonVerifiable);
        assert_eq!(detecter(&f, &SystemeSimule::new().repond("Confirm-SecureBootUEFI", Sortie { code: 1, texte: String::new() })).etat, Etat::NonVerifiable);
    }

    #[test]
    fn un_pack_externe_valide_remplace_les_fiches_embarquees() {
        let dossier = tempfile::tempdir().unwrap();
        let mut fiches = charger_embarquees();
        fiches.truncate(2);
        fiches[0].titre = "Titre du pack de l'atelier".into();
        std::fs::write(dossier.path().join(NOM_PACK_FICHES), serde_json::to_string(&fiches).unwrap()).unwrap();
        let (f, o) = charger_depuis(&[dossier.path().to_path_buf()]);
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].titre, "Titre du pack de l'atelier");
        assert!(matches!(o, OrigineFiches::Externe { nombre: 2, .. }));
    }

    #[test]
    fn un_pack_invalide_est_refuse_et_les_fiches_embarquees_restent() {
        let essais: [(&str, &str); 4] = [
            ("pas du json", "JSON invalide"),
            ("[]", "aucune fiche"),
            (r#"[{"id":"x"}]"#, "JSON invalide"),
            ("", "JSON invalide"),
        ];
        for (contenu, attendu) in essais {
            let dossier = tempfile::tempdir().unwrap();
            std::fs::write(dossier.path().join(NOM_PACK_FICHES), contenu).unwrap();
            let (f, o) = charger_depuis(&[dossier.path().to_path_buf()]);
            assert_eq!(f.len(), charger_embarquees().len(), "{contenu}");
            match o {
                OrigineFiches::Refusee { raison, .. } => assert!(raison.contains(attendu), "{contenu} : {raison}"),
                autre => panic!("{contenu} : {autre:?}"),
            }
        }
        // Un pack qui cite une action absente, un détecteur inconnu ou une KB mal écrite est refusé aussi.
        let mut base = charger_embarquees();
        for modif in [0, 1, 2] {
            let mut f = base.clone();
            match modif {
                0 => f[0].corrections[0].action_id = "n'existe.pas".into(),
                1 => f[0].detecteur = "inconnu".into(),
                _ => f[0].kb_declencheur = vec!["KB12".into()],
            }
            assert!(valider_pack(&f).is_err(), "modification {modif}");
        }
        assert!(valider_pack(&base).is_ok());
        base[0].sources.clear();
        assert!(valider_pack(&base).is_err());
    }

    #[test]
    fn sans_pack_les_fiches_sont_embarquees() {
        let dossier = tempfile::tempdir().unwrap();
        let (f, o) = charger_depuis(&[dossier.path().to_path_buf()]);
        assert_eq!(o, OrigineFiches::Embarquees);
        assert_eq!(f.len(), charger_embarquees().len());
    }
}
