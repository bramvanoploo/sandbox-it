#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--run") {
        eprintln!("sandbox-it --run bridge is planned for Milestone 4.");
        std::process::exit(2);
    }

    sandbox_it_lib::run();
}
