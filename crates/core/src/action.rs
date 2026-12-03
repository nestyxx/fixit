//! Une action de Fixit est une **donnée** : identifiant, libellé, risque, commandes, prérequis.
//! On peut ainsi l'afficher, la journaliser et la tester sans jamais l'exécuter.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Famille {
    Reparation,
    Nettoyage,
    Optimisation,
    Rapides,
    Outils,
}

/// Niveau de risque. Du plus doux au plus lourd : `Moyen` et au-delà demandent une confirmation explicite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risque {
    /// Ne modifie rien.
    Lecture,
    /// Modifie peu de choses, sans conséquence durable (cache, file d'impression…).
    Faible,
    /// Change des réglages ou supprime des données : confirmation.
    Moyen,
    /// Difficile ou impossible à annuler : confirmation forte.
    Eleve,
}

impl Risque {
    pub fn demande_confirmation(self) -> bool {
        self >= Risque::Moyen
    }
}

/// Type d'un paramètre saisi par l'utilisateur ; sert à le valider avant de l'insérer dans une commande.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GenreParametre {
    /// Texte libre sans caractère de contrôle ni guillemet.
    Texte,
    Entier,
    /// Adresse IPv4.
    Ip,
    /// Nom d'interface réseau (« Ethernet », « Wi-Fi »…).
    Interface,
    /// Identifiant winget ou PackageFullName : lettres, chiffres, point, tiret, souligné, étoile.
    Identifiant,
    /// Lettre de lecteur : `C:`.
    Lecteur,
    /// Dossier de destination : `D:\Recupere`.
    Dossier,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parametre {
    pub id: String,
    pub libelle: String,
    pub aide: String,
    pub genre: GenreParametre,
    pub obligatoire: bool,
    pub exemple: String,
}

/// Comment une commande s'exécute.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Genre {
    /// Programme avec ses arguments (jamais passés par un interpréteur : pas d'injection). `entree` : texte envoyé sur l'entrée standard.
    Exe { programme: String, args: Vec<String>, #[serde(default, skip_serializing_if = "Option::is_none")] entree: Option<String> },
    /// Script PowerShell (sortie forcée en UTF-8).
    PowerShell { script: String },
    /// Vide un dossier en gardant le dossier. `*` remplace un nom de dossier (ex. tous les profils). Variables `{systemroot}`, `{programdata}`… développées.
    /// `recursif: false` : seuls les fichiers du dossier sont supprimés, pas ses sous-dossiers.
    ViderDossier { chemin: String, #[serde(default = "vrai")] recursif: bool },
    /// Ouvre un outil Windows sans attendre sa fin (msinfo32, compmgmt.msc…).
    Lancer { programme: String, args: Vec<String> },
    /// Simple message dans la sortie et le journal.
    Info { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Commande {
    /// Étape affichée à l'utilisateur et écrite dans le journal.
    pub libelle: String,
    #[serde(flatten)]
    pub genre: Genre,
    /// Un échec de cette commande ne fait pas échouer l'action (nettoyages best-effort, comme dans les anciens scripts).
    #[serde(default)]
    pub echec_tolere: bool,
    /// Un échec arrête l'action (conversion de disque : on ne convertit pas si la validation échoue). Sinon les étapes suivantes continuent.
    #[serde(default)]
    pub bloquant: bool,
}

fn vrai() -> bool {
    true
}

impl Commande {
    pub fn exe(libelle: &str, programme: &str, args: &[&str]) -> Self {
        Self { libelle: libelle.into(), genre: Genre::Exe { programme: programme.into(), args: args.iter().map(|s| s.to_string()).collect(), entree: None }, echec_tolere: false, bloquant: false }
    }
    pub fn exe_avec_entree(libelle: &str, programme: &str, args: &[&str], entree: &str) -> Self {
        Self { libelle: libelle.into(), genre: Genre::Exe { programme: programme.into(), args: args.iter().map(|s| s.to_string()).collect(), entree: Some(entree.into()) }, echec_tolere: false, bloquant: false }
    }
    pub fn ps(libelle: &str, script: &str) -> Self {
        Self { libelle: libelle.into(), genre: Genre::PowerShell { script: script.into() }, echec_tolere: false, bloquant: false }
    }
    pub fn vider(libelle: &str, chemin: &str) -> Self {
        Self { libelle: libelle.into(), genre: Genre::ViderDossier { chemin: chemin.into(), recursif: true }, echec_tolere: true, bloquant: false }
    }
    pub fn supprimer_fichiers(libelle: &str, chemin: &str) -> Self {
        Self { libelle: libelle.into(), genre: Genre::ViderDossier { chemin: chemin.into(), recursif: false }, echec_tolere: true, bloquant: false }
    }
    pub fn bloque(mut self) -> Self {
        self.bloquant = true;
        self
    }
    pub fn lancer(libelle: &str, programme: &str, args: &[&str]) -> Self {
        Self { libelle: libelle.into(), genre: Genre::Lancer { programme: programme.into(), args: args.iter().map(|s| s.to_string()).collect() }, echec_tolere: false, bloquant: false }
    }
    pub fn info(message: &str) -> Self {
        Self { libelle: message.into(), genre: Genre::Info { message: message.into() }, echec_tolere: false, bloquant: false }
    }
    pub fn tolere(mut self) -> Self {
        self.echec_tolere = true;
        self
    }
}

/// Condition à remplir avant de lancer l'action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Prerequis {
    /// `Fixit.exe` doit être copié dans `%ProgramData%\Fixit` (les tâches planifiées y pointent).
    ExePermanent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub famille: Famille,
    /// Sous-titre de regroupement dans l'écran (« Windows Update », « Réseau »…).
    pub groupe: String,
    pub libelle: String,
    pub description: String,
    pub risque: Risque,
    /// Explication affichée avant confirmation : ce qui va être modifié, et comment revenir en arrière.
    pub avertissement: Option<String>,
    /// Texte à recopier pour confirmer (confirmation forte, ex. conversion MBR vers GPT).
    pub confirmation_forte: Option<String>,
    pub commandes: Vec<Commande>,
    pub parametres: Vec<Parametre>,
    pub prerequis: Vec<Prerequis>,
    /// Point de restauration automatique avant l'action.
    pub point_restauration: bool,
    /// Refusée sur un poste géré (domaine, Entra ID, Intune) sans `--forcer`.
    pub refuse_si_gere: bool,
    pub redemarrage_conseille: bool,
    /// La sortie contient un secret (clé Wi-Fi) : affichée, mais jamais journalisée ni historisée.
    pub sortie_sensible: bool,
}

impl Action {
    pub fn nouvelle(id: &str, famille: Famille, groupe: &str, libelle: &str, description: &str, risque: Risque, commandes: Vec<Commande>) -> Self {
        Self {
            id: id.into(),
            famille,
            groupe: groupe.into(),
            libelle: libelle.into(),
            description: description.into(),
            risque,
            avertissement: None,
            confirmation_forte: None,
            commandes,
            parametres: vec![],
            prerequis: vec![],
            point_restauration: false,
            refuse_si_gere: false,
            redemarrage_conseille: false,
            sortie_sensible: false,
        }
    }
    pub fn avertit(mut self, texte: &str) -> Self {
        self.avertissement = Some(texte.into());
        self
    }
    pub fn confirmation(mut self, texte: &str) -> Self {
        self.confirmation_forte = Some(texte.into());
        self
    }
    pub fn avec_point_restauration(mut self) -> Self {
        self.point_restauration = true;
        self
    }
    pub fn refuse_poste_gere(mut self) -> Self {
        self.refuse_si_gere = true;
        self
    }
    pub fn redemarrage(mut self) -> Self {
        self.redemarrage_conseille = true;
        self
    }
    pub fn sensible(mut self) -> Self {
        self.sortie_sensible = true;
        self
    }
    pub fn avec_prerequis(mut self, p: Prerequis) -> Self {
        self.prerequis.push(p);
        self
    }
    pub fn avec_parametre(mut self, id: &str, libelle: &str, aide: &str, genre: GenreParametre, obligatoire: bool, exemple: &str) -> Self {
        self.parametres.push(Parametre { id: id.into(), libelle: libelle.into(), aide: aide.into(), genre, obligatoire, exemple: exemple.into() });
        self
    }
}

// ------------------------------------------------------------------------------------------ paramètres

/// Valide une saisie selon son genre. Messages d'aide en français : ils servent de contrôle de saisie dans l'interface
/// (les pièges observés à l'atelier : barre oblique inverse oubliée, `C:/` au lieu de `C:\`, lettre de lecteur erronée).
pub fn valider_parametre(genre: GenreParametre, valeur: &str) -> Result<(), String> {
    let v = valeur.trim();
    if v.chars().any(|c| c.is_control() || c == '"' || c == '`' || c == '%' || c == '|' || c == '&' || c == '<' || c == '>' || c == '^') {
        return Err("Caractères interdits : guillemets, % | & < > ^ et caractères de contrôle.".into());
    }
    match genre {
        GenreParametre::Texte => {
            if v.is_empty() {
                return Err("Valeur vide.".into());
            }
            Ok(())
        }
        GenreParametre::Entier => v.parse::<u32>().map(|_| ()).map_err(|_| "Entrez un nombre entier (ex. 0).".into()),
        GenreParametre::Ip => {
            let parts: Vec<&str> = v.split('.').collect();
            if parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()) && p.parse::<u16>().map(|n| n <= 255).unwrap_or(false)) {
                Ok(())
            } else {
                Err("Adresse IPv4 invalide (ex. 1.1.1.1).".into())
            }
        }
        GenreParametre::Interface => {
            if v.is_empty() || v.len() > 64 || !v.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' || c == '.' || c == '(' || c == ')') {
                Err("Nom d'interface invalide : copiez-le tel qu'affiché (ex. Ethernet, Wi-Fi).".into())
            } else {
                Ok(())
            }
        }
        GenreParametre::Identifiant => {
            if v.is_empty() || v.len() > 128 || !v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '*' | '~')) {
                Err("Identifiant invalide : lettres, chiffres, point, tiret et souligné uniquement.".into())
            } else {
                Ok(())
            }
        }
        GenreParametre::Lecteur => {
            let b: Vec<char> = v.chars().collect();
            if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == ':' {
                Ok(())
            } else if v.ends_with('\\') || v.ends_with('/') {
                Err("Écrivez le lecteur sans barre oblique finale : C: (et non C:\\ ni C:/).".into())
            } else {
                Err("Lettre de lecteur invalide : une lettre suivie de deux-points, ex. C:".into())
            }
        }
        GenreParametre::Dossier => {
            let b: Vec<char> = v.chars().collect();
            if v.contains('/') {
                return Err("Utilisez la barre oblique inverse : D:\\Dossier (et non D:/Dossier).".into());
            }
            if b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == ':' && b[2] == '\\' {
                Ok(())
            } else {
                Err("Dossier invalide : indiquez le chemin complet, ex. D:\\Recupere.".into())
            }
        }
    }
}

/// Valeurs fournies pour une exécution : paramètres de l'action + valeurs internes (`exe_permanent`, `horodatage`, `lecteur_systeme`).
pub type Valeurs = BTreeMap<String, String>;

/// Remplace `{nom}` par sa valeur dans un texte de commande. Un nom inconnu est une erreur (on n'exécute jamais une commande à moitié résolue).
pub fn remplacer(modele: &str, valeurs: &Valeurs) -> Result<String, String> {
    let mut sortie = String::with_capacity(modele.len());
    let mut reste = modele;
    while let Some(debut) = reste.find('{') {
        sortie.push_str(&reste[..debut]);
        let apres = &reste[debut + 1..];
        let Some(fin) = apres.find('}') else {
            // accolade seule (ex. dans un script PowerShell) : conservée telle quelle
            sortie.push_str(&reste[debut..]);
            return Ok(sortie);
        };
        let nom = &apres[..fin];
        // Un nom de paramètre est fait de lettres, chiffres et soulignés ; sinon c'est une accolade de script PowerShell.
        if !nom.is_empty() && nom.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && nom.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
            match valeurs.get(nom) {
                Some(v) => sortie.push_str(v),
                None => return Err(format!("valeur manquante pour {{{nom}}}")),
            }
            reste = &apres[fin + 1..];
        } else {
            sortie.push('{');
            reste = apres;
        }
    }
    sortie.push_str(reste);
    Ok(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risque_ordre_et_confirmation() {
        assert!(Risque::Lecture < Risque::Faible && Risque::Faible < Risque::Moyen && Risque::Moyen < Risque::Eleve);
        assert!(!Risque::Faible.demande_confirmation());
        assert!(Risque::Moyen.demande_confirmation());
        assert!(Risque::Eleve.demande_confirmation());
    }

    #[test]
    fn lecteur_pieges_de_saisie() {
        assert!(valider_parametre(GenreParametre::Lecteur, "C:").is_ok());
        assert!(valider_parametre(GenreParametre::Lecteur, "d:").is_ok());
        let e = valider_parametre(GenreParametre::Lecteur, "C:\\").unwrap_err();
        assert!(e.contains("sans barre"));
        assert!(valider_parametre(GenreParametre::Lecteur, "C:/").is_err());
        assert!(valider_parametre(GenreParametre::Lecteur, "C").is_err());
        assert!(valider_parametre(GenreParametre::Lecteur, "CD:").is_err());
    }

    #[test]
    fn dossier_pieges_de_saisie() {
        assert!(valider_parametre(GenreParametre::Dossier, "D:\\Recupere").is_ok());
        assert!(valider_parametre(GenreParametre::Dossier, "D:/Recupere").unwrap_err().contains("barre oblique inverse"));
        assert!(valider_parametre(GenreParametre::Dossier, "Recupere").is_err());
    }

    #[test]
    fn ip_et_entier() {
        assert!(valider_parametre(GenreParametre::Ip, "1.1.1.1").is_ok());
        assert!(valider_parametre(GenreParametre::Ip, "256.1.1.1").is_err());
        assert!(valider_parametre(GenreParametre::Ip, "1.1.1").is_err());
        assert!(valider_parametre(GenreParametre::Ip, "a.b.c.d").is_err());
        assert!(valider_parametre(GenreParametre::Entier, "0").is_ok());
        assert!(valider_parametre(GenreParametre::Entier, "-1").is_err());
        assert!(valider_parametre(GenreParametre::Entier, "").is_err());
    }

    #[test]
    fn caracteres_d_injection_refuses() {
        for mauvais in ["a & b", "a|b", "\"x\"", "a%PATH%", "a`b", "a\nb"] {
            assert!(valider_parametre(GenreParametre::Texte, mauvais).is_err(), "{mauvais:?}");
        }
        assert!(valider_parametre(GenreParametre::Interface, "Wi-Fi").is_ok());
        assert!(valider_parametre(GenreParametre::Interface, "Ethernet 2").is_ok());
        assert!(valider_parametre(GenreParametre::Identifiant, "Microsoft.PowerToys").is_ok());
        assert!(valider_parametre(GenreParametre::Identifiant, "a;b").is_err());
    }

    #[test]
    fn remplacement_de_valeurs() {
        let mut v = Valeurs::new();
        v.insert("disque".into(), "0".into());
        assert_eq!(remplacer("mbr2gpt /validate /disk:{disque}", &v).unwrap(), "mbr2gpt /validate /disk:0");
        assert!(remplacer("x {inconnu}", &v).is_err());
    }

    #[test]
    fn accolades_de_script_powershell_conservees() {
        let v = Valeurs::new();
        let s = "if ($a) { Write-Host 'x' } else { exit 1 }; $h = @{ A = 1 }";
        assert_eq!(remplacer(s, &v).unwrap(), s);
    }

    #[test]
    fn serialisation_d_une_commande() {
        let c = Commande::exe("Analyse", "sfc", &["/scannow"]);
        let j = serde_json::to_value(&c).unwrap();
        assert_eq!(j["type"], "exe");
        assert_eq!(j["programme"], "sfc");
        let retour: Commande = serde_json::from_value(j).unwrap();
        assert_eq!(retour, c);
    }
}
