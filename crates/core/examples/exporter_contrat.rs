//! Écrit `docs/catalogue.json` (actions et fiches embarquées) sur la sortie standard :
//! `cargo run -q -p fixit-core --example exporter_contrat > docs/catalogue.json`
//! Un test échoue si le fichier du dépôt n'est pas à jour.

fn main() {
    println!("{}", serde_json::to_string_pretty(&fixit_core::contrat::catalogue_embarque()).unwrap());
}
