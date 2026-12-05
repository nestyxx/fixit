//! Préréglages d'atelier : des enchaînements d'actions du catalogue, définis en données (`data/preregalages.json`).
//!
//! Chaque préréglage devient une action ordinaire (`preregalage.<id>`) : il passe par les mêmes garde-fous que les
//! actions qu'il contient (version de Windows, confirmation, point de restauration, journal, simulation). Un atelier
//! peut poser son propre `preregalages.json` à côté de `Fixit.exe` (ou dans `C:\ProgramData\Fixit`) ; un fichier
//! invalide est ignoré et les préréglages intégrés sont utilisés.

use serde::Deserialize;

use crate::action::{Action, Commande, Famille, Risque};

const DONNEES: &str = include_str!("../data/preregalages.json");

/// Nom du fichier facultatif d'un atelier.
pub const NOM_FICHIER: &str = "preregalages.json";

#[derive(Debug, Clone, Deserialize)]
pub struct Prereglage {
    pub id: String,
    pub libelle: String,
    pub description: String,
    /// Identifiants d'actions du catalogue, dans l'ordre. Ni paramètres, ni autre préréglage.
    pub actions: Vec<String>,
}

pub fn embarques() -> Vec<Prereglage> {
    serde_json::from_str(DONNEES).expect("data/preregalages.json invalide")
}

/// Préréglages à utiliser : fichier de l'atelier s'il est valide, sinon ceux de Fixit. Les tests ne lisent jamais le disque.
pub fn charger(base: &[Action]) -> Vec<Prereglage> {
    if !cfg!(test) {
        for d in crate::problemes::dossiers_packs_externes() {
            let chemin = d.join(NOM_FICHIER);
            if !chemin.is_file() {
                continue;
            }
            if let Ok(t) = std::fs::read_to_string(&chemin)
                && let Ok(v) = serde_json::from_str::<Vec<Prereglage>>(t.trim_start_matches('\u{feff}'))
                && verifier(&v, base).is_ok()
            {
                return v;
            }
            break;
        }
    }
    embarques()
}

/// Contrôle des définitions : identifiants uniques, actions connues, sans paramètre, non vides.
pub fn verifier(defs: &[Prereglage], base: &[Action]) -> Result<(), String> {
    if defs.is_empty() {
        return Err("aucun préréglage".into());
    }
    let mut ids = std::collections::HashSet::new();
    for p in defs {
        if p.id.is_empty() || !p.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') || !ids.insert(p.id.clone()) {
            return Err(format!("identifiant invalide ou en double : « {} »", p.id));
        }
        if p.libelle.trim().is_empty() || p.description.trim().is_empty() || p.actions.is_empty() {
            return Err(format!("{} : libellé, description ou actions vides", p.id));
        }
        for id in &p.actions {
            match base.iter().find(|a| &a.id == id) {
                None => return Err(format!("{} : action inconnue « {id} »", p.id)),
                Some(a) if !a.parametres.is_empty() => return Err(format!("{} : « {id} » demande des paramètres, impossible dans un préréglage", p.id)),
                Some(a) if a.confirmation_forte.is_some() => return Err(format!("{} : « {id} » demande une confirmation écrite, impossible dans un préréglage", p.id)),
                Some(_) => {}
            }
        }
    }
    Ok(())
}

/// Transforme chaque préréglage en action composite. `base` : les actions du catalogue (sans préréglages).
pub fn actions(base: &[Action]) -> Vec<Action> {
    let defs = charger(base);
    if verifier(&defs, base).is_err() {
        return vec![];
    }
    defs.iter().map(|p| composer(p, base)).collect()
}

/// Les préréglages intégrés à Fixit, sans lire de fichier d'atelier (catalogue du dépôt, `docs/catalogue.json`).
pub fn actions_embarquees(base: &[Action]) -> Vec<Action> {
    embarques().iter().map(|p| composer(p, base)).collect()
}

fn composer(p: &Prereglage, base: &[Action]) -> Action {
    let membres: Vec<&Action> = p.actions.iter().filter_map(|id| base.iter().find(|a| &a.id == id)).collect();
    let risque = membres.iter().map(|a| a.risque).max().unwrap_or(Risque::Lecture);
    let total = membres.len();
    let mut commandes: Vec<Commande> = Vec::new();
    for (i, a) in membres.iter().enumerate() {
        commandes.push(Commande::info(&format!("Préréglage, étape {}/{total} : {}", i + 1, a.libelle)));
        commandes.extend(a.commandes.iter().cloned());
    }
    let liste = membres.iter().map(|a| a.libelle.as_str()).collect::<Vec<_>>().join(", ");
    let mut action = Action::nouvelle(
        &format!("preregalage.{}", p.id), Famille::Rapides, "Préréglages d'atelier", &p.libelle,
        &format!("{} Enchaîne : {liste}.", p.description), risque, commandes,
    );
    if risque.demande_confirmation() {
        let mut texte = format!("Ce préréglage enchaîne {total} actions : {liste}. Les avertissements de chacune s'appliquent.");
        for a in membres.iter().filter(|a| a.avertissement.is_some()) {
            texte.push_str(&format!(" {} : {}", a.libelle, a.avertissement.as_deref().unwrap_or_default()));
        }
        action = action.avertit(&texte);
    }
    action.point_restauration = membres.iter().any(|a| a.point_restauration);
    action.refuse_si_gere = membres.iter().any(|a| a.refuse_si_gere);
    action.redemarrage_conseille = membres.iter().any(|a| a.redemarrage_conseille);
    for a in &membres {
        for q in &a.prerequis {
            if !action.prerequis.contains(q) {
                action.prerequis.push(*q);
            }
        }
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Vec<Action> {
        crate::catalogue::actions_sans_preregalages()
    }

    #[test]
    fn les_preregalages_embarques_sont_valides() {
        verifier(&embarques(), &base()).unwrap();
    }

    #[test]
    fn un_preregalage_est_une_action_du_catalogue() {
        let a = crate::catalogue::trouver("preregalage.poste-lent").expect("préréglage absent du catalogue");
        assert_eq!(a.famille, Famille::Rapides);
        assert!(a.commandes.len() > 5, "contient les commandes de toutes les étapes");
        assert!(a.commandes.iter().any(|c| c.libelle.starts_with("Préréglage, étape 1/5")));
        assert!(a.risque >= Risque::Moyen, "nettoyage complet : confirmation");
        assert!(a.avertissement.as_deref().unwrap_or("").contains("Nettoyage complet"));
    }

    #[test]
    fn le_bilan_de_sante_ne_modifie_rien() {
        let a = crate::catalogue::trouver("preregalage.bilan-sante").unwrap();
        assert_eq!(a.risque, Risque::Lecture);
        assert!(!a.point_restauration && !a.refuse_si_gere);
    }

    #[test]
    fn definitions_invalides_refusees() {
        let b = base();
        let def = |actions: &[&str]| Prereglage { id: "x".into(), libelle: "X".into(), description: "d".into(), actions: actions.iter().map(|s| s.to_string()).collect() };
        assert!(verifier(&[def(&["n'existe.pas"])], &b).unwrap_err().contains("inconnue"));
        assert!(verifier(&[def(&["outils.dns-changer"])], &b).unwrap_err().contains("paramètres"));
        assert!(verifier(&[def(&["outils.gpt-convertir"])], &b).is_err());
        assert!(verifier(&[def(&[])], &b).is_err());
        assert!(verifier(&[def(&["reparation.sfc"]), def(&["reparation.sfc"])], &b).unwrap_err().contains("double"));
    }
}
