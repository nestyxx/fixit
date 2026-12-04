//! Écrit le catalogue et les fiches en JSON sur la sortie standard, pour le mode démonstration de l'interface :
//! `cargo run -q -p fixit-core --example exporter_catalogue > src/demo-donnees.json`

fn main() {
    let sortie = serde_json::json!({
        "actions": fixit_core::catalogue::toutes_les_actions(),
        "fiches": fixit_core::problemes::charger(),
    });
    println!("{}", serde_json::to_string(&sortie).unwrap());
}
