//! Règles de prise en charge de Windows : Windows 11 poste de travail, dans une version encore maintenue.
//!
//! Les dates et numéros de build sont dans `data/versions-windows.json` (embarqué dans l'exécutable) pour pouvoir
//! les mettre à jour sans toucher au code. Source : Microsoft Learn (cycle de vie de Windows 11).

use serde::{Deserialize, Serialize};

use crate::systeme::Systeme;

const DONNEES: &str = include_str!("../data/versions-windows.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Palier {
    pub nom: String,
    pub build: u32,
    pub fin_maintenance_home_pro: String,
    pub fin_maintenance_entreprise_education: String,
    /// `None` : toutes les éditions ; sinon liste de fragments de nom d'édition (insensible à la casse).
    pub editions_acceptees: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Regles {
    pub consulte_le: String,
    pub build_minimale_toutes_editions: u32,
    pub paliers: Vec<Palier>,
}

impl Regles {
    pub fn embarquees() -> Self {
        serde_json::from_str(DONNEES).expect("data/versions-windows.json invalide")
    }
}

/// Ce qu'on sait du poste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InfoWindows {
    pub build: u32,
    /// 1 = poste de travail, 2 = contrôleur de domaine, 3 = serveur.
    pub type_produit: u32,
    pub edition: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "etat", rename_all = "snake_case")]
pub enum Verdict {
    /// Pris en charge. `avertissement` : version acceptée mais proche de la fin de maintenance, etc.
    Accepte { version: String, avertissement: Option<String> },
    Refuse { raison: String },
    /// Contrôle ignoré par `FIXIT_ALLOW_UNSUPPORTED_OS=1` (machines de test).
    Ignore,
}

impl Verdict {
    pub fn est_accepte(&self) -> bool {
        !matches!(self, Verdict::Refuse { .. })
    }
}

/// Script PowerShell de lecture (même requête que les anciens scripts).
pub const SCRIPT_DETECTION: &str = "$o = Get-CimInstance Win32_OperatingSystem; $e = (Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion').EditionID; '{0} {1} {2}' -f $o.BuildNumber, $o.ProductType, $e";

/// Lit « build type edition » (sortie du script ci-dessus).
pub fn analyser_detection(texte: &str) -> Option<InfoWindows> {
    let mut it = texte.split_whitespace();
    let build = it.next()?.parse().ok()?;
    let type_produit = it.next()?.parse().ok()?;
    let edition = it.next().unwrap_or("inconnue").to_string();
    Some(InfoWindows { build, type_produit, edition })
}

pub fn detecter(systeme: &dyn Systeme) -> Option<InfoWindows> {
    let s = systeme.powershell(SCRIPT_DETECTION);
    if s.code != 0 {
        return None;
    }
    analyser_detection(&s.texte)
}

fn edition_correspond(edition: &str, fragments: &[String]) -> bool {
    let e = edition.to_lowercase();
    fragments.iter().any(|f| e.contains(&f.to_lowercase()))
}

/// Applique les règles. Messages en français, identiques dans l'esprit à ceux des anciens scripts.
pub fn verifier(info: &InfoWindows, regles: &Regles) -> Verdict {
    if info.type_produit != 1 {
        return Verdict::Refuse { raison: "Fixit est prévu pour Windows 11 sur poste de travail, pas pour Windows Server.".into() };
    }
    let versions_acceptees = "Versions acceptées : 25H2 (build 26200), 26H1 (28000), 26H2 (26300) et suivantes";
    if info.build < regles.paliers.iter().map(|p| p.build).min().unwrap_or(26100) {
        return Verdict::Refuse { raison: format!("Build {} trop ancienne. Fixit demande Windows 11 25H2 ou plus récent. {versions_acceptees}.", info.build) };
    }
    if info.build >= regles.build_minimale_toutes_editions {
        let nom = regles.paliers.iter().filter(|p| p.build <= info.build).max_by_key(|p| p.build).map(|p| p.nom.clone()).unwrap_or_default();
        return Verdict::Accepte { version: format!("Windows 11 {nom} (build {})", info.build), avertissement: None };
    }
    // Entre le plus ancien palier et la build minimale : seules certaines éditions sont acceptées.
    let palier = regles.paliers.iter().filter(|p| p.build <= info.build).max_by_key(|p| p.build).expect("palier");
    match &palier.editions_acceptees {
        Some(editions) if edition_correspond(&info.edition, editions) => Verdict::Accepte {
            version: format!("Windows 11 {} (build {})", palier.nom, info.build),
            avertissement: Some(format!(
                "Windows 11 {} {} n'est maintenue que jusqu'au {}.",
                palier.nom, info.edition, palier.fin_maintenance_entreprise_education
            )),
        },
        _ => Verdict::Refuse {
            raison: format!(
                "Windows 11 {} ne reçoit plus de mises à jour en édition {} (fin de maintenance : {}). {versions_acceptees}. Build détectée : {}.",
                palier.nom, info.edition, palier.fin_maintenance_home_pro, info.build
            ),
        },
    }
}

/// Le refus peut-il être levé en **mode atelier** ? Oui pour un Windows 11 poste de travail dont la version n'est plus
/// maintenue (24H2 Home/Pro après le 14 octobre 2026, par exemple), jamais pour un serveur, une build trop ancienne
/// (Windows 10, 23H2…) ou une version illisible : les commandes de Fixit n'ont pas été prévues pour ces systèmes.
pub fn contournable(info: &InfoWindows, regles: &Regles) -> bool {
    info.type_produit == 1 && info.build >= regles.paliers.iter().map(|p| p.build).min().unwrap_or(26100)
}

/// Contrôle complet : lit le système, tient compte de `FIXIT_ALLOW_UNSUPPORTED_OS=1`.
pub fn controler(systeme: &dyn Systeme, regles: &Regles) -> (Option<InfoWindows>, Verdict) {
    let info = detecter(systeme);
    if systeme.variable("FIXIT_ALLOW_UNSUPPORTED_OS").as_deref() == Some("1") {
        return (info, Verdict::Ignore);
    }
    match &info {
        Some(i) => {
            let v = verifier(i, regles);
            (info, v)
        }
        None => (None, Verdict::Refuse { raison: "Impossible de lire la version de Windows.".into() }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::systeme::{Sortie, SystemeSimule};

    fn info(build: u32, t: u32, ed: &str) -> InfoWindows {
        InfoWindows { build, type_produit: t, edition: ed.into() }
    }

    #[test]
    fn mode_atelier_seulement_pour_windows_11_poste_de_travail() {
        let r = Regles::embarquees();
        assert!(contournable(&info(26100, 1, "Professional"), &r), "24H2 Pro : contournable");
        assert!(contournable(&info(26200, 1, "Professional"), &r));
        assert!(!contournable(&info(22631, 1, "Professional"), &r), "23H2 : trop ancienne");
        assert!(!contournable(&info(19045, 1, "Professional"), &r), "Windows 10");
        assert!(!contournable(&info(26100, 3, "ServerStandard"), &r), "serveur");
    }

    #[test]
    fn donnees_embarquees_valides() {
        let r = Regles::embarquees();
        assert_eq!(r.build_minimale_toutes_editions, 26200);
        assert_eq!(r.paliers.len(), 4);
    }

    #[test]
    fn versions_recentes_acceptees() {
        let r = Regles::embarquees();
        for b in [26200, 26300, 28000, 29000] {
            assert!(verifier(&info(b, 1, "Professional"), &r).est_accepte(), "build {b}");
        }
    }

    #[test]
    fn serveur_refuse() {
        let r = Regles::embarquees();
        assert!(!verifier(&info(26300, 3, "ServerStandard"), &r).est_accepte());
        assert!(!verifier(&info(26300, 2, "ServerStandard"), &r).est_accepte());
    }

    #[test]
    fn build_trop_ancienne_refusee() {
        let r = Regles::embarquees();
        assert!(!verifier(&info(22631, 1, "Professional"), &r).est_accepte());
        assert!(!verifier(&info(19045, 1, "Professional"), &r).est_accepte());
    }

    #[test]
    fn vingt_quatre_h2_seulement_entreprise_et_education() {
        let r = Regles::embarquees();
        assert!(!verifier(&info(26100, 1, "Professional"), &r).est_accepte());
        assert!(!verifier(&info(26100, 1, "Core"), &r).est_accepte());
        for ed in ["Enterprise", "Education", "EnterpriseS"] {
            match verifier(&info(26100, 1, ed), &r) {
                Verdict::Accepte { avertissement: Some(a), .. } => assert!(a.contains("2027-10-12")),
                autre => panic!("{ed} : {autre:?}"),
            }
        }
    }

    #[test]
    fn analyse_de_la_detection() {
        assert_eq!(analyser_detection("26200 1 Professional\n"), Some(info(26200, 1, "Professional")));
        assert_eq!(analyser_detection("n'importe quoi"), None);
        assert_eq!(analyser_detection(""), None);
    }

    #[test]
    fn controle_complet_et_variable_de_test() {
        let r = Regles::embarquees();
        let s = SystemeSimule::new().repond("Win32_OperatingSystem", Sortie::ok("26100 1 Core"));
        let (_, v) = controler(&s, &r);
        assert!(!v.est_accepte());
        let s2 = SystemeSimule::new().repond("Win32_OperatingSystem", Sortie::ok("26100 1 Core")).avec_variable("FIXIT_ALLOW_UNSUPPORTED_OS", "1");
        assert_eq!(controler(&s2, &r).1, Verdict::Ignore);
        let s3 = SystemeSimule::new();
        assert!(!controler(&s3, &r).1.est_accepte());
    }
}
