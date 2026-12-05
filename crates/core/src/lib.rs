//! Cœur de Fixit : toute la logique qui ne dépend pas de l'interface.
//!
//! Les actions sont des **données** (voir `action`, `catalogue`) : on peut les afficher, les journaliser et les tester
//! sans les exécuter. Tout accès au système passe par des traits (`Systeme`, `Executeur`) qu'on remplace par des
//! données simulées dans les tests : `cargo test` ne touche jamais à un vrai poste.

pub mod action;
pub mod catalogue;
pub mod catalogue_atelier;
pub mod cli;
pub mod contrat;
pub mod decodage;
pub mod diagnostic;
pub mod executeur;
pub mod historique;
pub mod journal;
pub mod moteur;
pub mod preregalages;
pub mod problemes;
pub mod secours;
pub mod systeme;
pub mod versions;

/// Numéro de version de Fixit (celui du workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Codes de retour du mode ligne de commande (identiques à ceux des anciens scripts).
pub mod codes {
    pub const OK: i32 = 0;
    pub const ETAPE_ECHOUEE: i32 = 1;
    pub const OPTION_INVALIDE: i32 = 2;
    pub const POINT_RESTAURATION_IMPOSSIBLE: i32 = 3;
    pub const REFUSE_POSTE_GERE: i32 = 4;
    pub const PAS_ADMINISTRATEUR: i32 = 5;
    pub const WINDOWS_NON_PRIS_EN_CHARGE: i32 = 6;
}
