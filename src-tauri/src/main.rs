#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--run" {
            let Some(profile_id) = args.next() else {
                eprintln!("Usage: sandbox-it --run <profile-id>");
                std::process::exit(2);
            };
            let code = sandbox_it_lib::bridge::run_headless_profile(&profile_id);
            std::process::exit(code);
        }
    }

    sandbox_it_lib::run();
}
