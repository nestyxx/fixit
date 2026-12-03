// Pas de console en plus de la fenêtre en version finale ; le mode ligne de commande rattache celle du parent.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if fixit_core::cli::est_mode_console(&args) {
        std::process::exit(fixit_lib::executer_console(&args));
    }
    fixit_lib::run()
}
