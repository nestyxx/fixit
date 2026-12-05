//! Contrat de télécommande : ce que Fixit publie pour être lu par une machine (un skill Claude, un outil de supervision).
//!
//! - `docs/catalogue.json` (aussi publié avec chaque version) : le « registre » des actions, des fiches de problèmes connus,
//!   des codes de retour et des options. Il est **généré** par `cargo run -q -p fixit-core --example exporter_contrat`
//!   et un test échoue s'il n'est pas à jour : quiconque ajoute une action ou une fiche doit le régénérer.
//! - `--json` en ligne de commande : mêmes données, sur la sortie standard (`--lister`, `--diagnostic`, `--problemes`,
//!   `--version`, et le résultat d'une action avec `--silencieux`).
//!
//! `SCHEMA` change quand la forme du JSON change de façon incompatible (champ retiré ou renommé) ; ajouter un champ ne le change pas.

use serde_json::{Value, json};

use crate::action::{Action, Genre, Risque};
use crate::problemes::{DETECTEURS, Fiche};

/// Version de la forme du JSON.
pub const SCHEMA: u32 = 1;

/// Origine : lettres, chiffres, point, tiret, souligné ; 40 caractères au plus (valeur de `--origine=`).
pub fn origine_valide(o: &str) -> bool {
    !o.is_empty() && o.len() <= 40 && o.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Enveloppe commune des sorties `--json`.
pub fn enveloppe(extra: Value) -> Value {
    let mut v = json!({ "schema": SCHEMA, "fixit_version": crate::VERSION });
    if let (Some(o), Some(e)) = (v.as_object_mut(), extra.as_object()) {
        for (k, val) in e {
            o.insert(k.clone(), val.clone());
        }
    }
    v
}

pub fn version() -> Value {
    enveloppe(json!({}))
}

pub fn erreur(message: &str, code: i32) -> Value {
    enveloppe(json!({ "erreur": message, "code": code }))
}

fn action_json(a: &Action) -> Value {
    let lecture_seule = a.risque == Risque::Lecture;
    let mut v = json!({
        "id": a.id,
        "famille": a.famille,
        "groupe": a.groupe,
        "libelle": a.libelle,
        "description": a.description,
        "risque": a.risque,
        "lecture_seule": lecture_seule,
        "demande_confirmation": a.risque.demande_confirmation(),
        // Une confirmation écrite ne peut pas être donnée avec --silencieux : l'action n'est lançable qu'au clavier.
        "confirmation_ecrite": a.confirmation_forte.is_some(),
        "avertissement": a.avertissement,
        "parametres": a.parametres,
        "prerequis": a.prerequis,
        "point_restauration": a.point_restauration,
        "refuse_si_gere": a.refuse_si_gere,
        "redemarrage_conseille": a.redemarrage_conseille,
        "sortie_sensible": a.sortie_sensible,
        "etapes": a.commandes.iter().filter(|c| !matches!(c.genre, Genre::Info { .. })).map(|c| c.libelle.clone()).collect::<Vec<_>>(),
    });
    // Les commandes elles-mêmes ne sont publiées que pour les actions en lecture seule : elles peuvent être lues telles quelles.
    // Toute action qui modifie le poste se lance par `Fixit.exe --action=<id>` (garde-fous, journal, simulation).
    if lecture_seule && !a.sortie_sensible {
        v["commandes"] = serde_json::to_value(&a.commandes).unwrap_or(Value::Null);
    }
    v
}

fn fiche_json(f: &Fiche) -> Value {
    json!({
        "id": f.id,
        "titre": f.titre,
        "statut": f.statut,
        "symptomes": f.symptomes,
        "resume": f.resume,
        "versions_windows": f.versions_windows,
        "kb_declencheur": f.kb_declencheur,
        "kb_correctif": f.kb_correctif,
        "detecteur": f.detecteur,
        "corrections": f.corrections,
        "retour_arriere": f.retour_arriere,
    })
}

const OPTIONS: &[(&str, &str)] = &[
    ("--version", "Version de Fixit (avec --json : version et schéma)"),
    ("--lister", "Catalogue des actions (avec --json : ce document)"),
    ("--diagnostic", "État du poste, lecture seule (avec --json : rubriques)"),
    ("--problemes", "Analyse des problèmes connus, lecture seule (avec --json : constats)"),
    ("--action=<id>", "Exécute une action du catalogue (répétable)"),
    ("--param=nom=valeur", "Paramètre d'une action (répétable)"),
    ("--silencieux", "Aucune question ; obligatoire avec --json pour lancer une action"),
    ("--simulation", "Décrit les commandes sans les lancer"),
    ("--json", "Sortie JSON sur la sortie standard"),
    ("--origine=<texte>", "Inscrit l'origine de la demande (ex. support) au journal et au JSON"),
    ("--forcer", "Poste géré (domaine, Entra ID, Intune) : décision explicite du responsable seulement"),
    ("--atelier", "Windows 11 non maintenu : décision explicite du responsable seulement"),
    ("--sans-point-restauration", "Continue sans point de restauration"),
];

/// Le document complet (`catalogue.json`). `actions` et `fiches` : ceux que cet exécutable propose (ou ceux qui sont embarqués,
/// pour le fichier du dépôt, afin qu'un pack d'atelier local n'en change pas le contenu).
pub fn catalogue(actions: &[Action], fiches: &[Fiche]) -> Value {
    let mut actions: Vec<&Action> = actions.iter().collect();
    actions.sort_by(|a, b| a.id.cmp(&b.id));
    let mut fiches: Vec<&Fiche> = fiches.iter().collect();
    fiches.sort_by(|a, b| a.id.cmp(&b.id));
    enveloppe(json!({
        "lisez_moi": "Fichier généré : cargo run -q -p fixit-core --example exporter_contrat > docs/catalogue.json. Ne pas modifier à la main. Voir docs/telecommande.md.",
        "codes_retour": {
            "0": "réussi",
            "1": "une étape a échoué",
            "2": "option invalide",
            "3": "point de restauration impossible",
            "4": "poste géré : action refusée (--forcer)",
            "5": "droits administrateur manquants",
            "6": "version de Windows non prise en charge (--atelier sous conditions)",
        },
        "options": OPTIONS.iter().map(|(o, d)| json!({ "option": o, "description": d })).collect::<Vec<_>>(),
        "detecteurs": DETECTEURS,
        "actions": actions.into_iter().map(action_json).collect::<Vec<_>>(),
        "fiches": fiches.into_iter().map(fiche_json).collect::<Vec<_>>(),
    }))
}

/// Le catalogue du dépôt : actions et fiches embarquées uniquement.
pub fn catalogue_embarque() -> Value {
    let base = crate::catalogue::actions_sans_preregalages();
    let mut actions = base.clone();
    actions.extend(crate::preregalages::actions_embarquees(&base));
    catalogue(&actions, &crate::problemes::charger_embarquees())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normaliser(t: &str) -> String {
        t.replace("\r\n", "\n").trim().to_string()
    }

    #[test]
    fn le_catalogue_json_du_depot_est_a_jour() {
        let chemin = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/catalogue.json");
        let attendu = serde_json::to_string_pretty(&catalogue_embarque()).unwrap();
        let lu = std::fs::read_to_string(chemin).unwrap_or_default();
        assert!(
            normaliser(&lu) == normaliser(&attendu),
            "docs/catalogue.json n'est pas à jour. Régénérez-le : cargo run -q -p fixit-core --example exporter_contrat > docs/catalogue.json"
        );
    }

    #[test]
    fn le_catalogue_contient_toutes_les_actions_et_les_fiches() {
        let c = catalogue_embarque();
        let n = c["actions"].as_array().unwrap().len();
        assert_eq!(n, crate::catalogue::toutes_les_actions().len());
        assert!(c["fiches"].as_array().unwrap().len() >= 10);
        assert_eq!(c["schema"], SCHEMA);
        assert_eq!(c["fixit_version"], crate::VERSION);
    }

    #[test]
    fn les_commandes_ne_sont_publiees_que_pour_les_lectures_seules() {
        let c = catalogue_embarque();
        for a in c["actions"].as_array().unwrap() {
            let lecture = a["lecture_seule"].as_bool().unwrap();
            assert_eq!(a.get("commandes").is_some(), lecture && !a["sortie_sensible"].as_bool().unwrap(), "{}", a["id"]);
        }
        let sante = c["actions"].as_array().unwrap().iter().find(|a| a["id"] == "outils.sante-disques").unwrap();
        assert!(sante["commandes"][0]["script"].as_str().unwrap().contains("Get-"));
    }

    #[test]
    fn origine_valide_refuse_les_valeurs_dangereuses() {
        assert!(origine_valide("support"));
        assert!(origine_valide("skill-support_2"));
        assert!(!origine_valide(""));
        assert!(!origine_valide("a b"));
        assert!(!origine_valide("x;rm"));
        assert!(!origine_valide(&"a".repeat(41)));
    }
}
