#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--hidden" {
            sandbox_it_lib::set_hidden_launch();
            continue;
        }
        if arg == "--run" {
            let Some(profile_id) = args.next() else {
                eprintln!("Usage: sandbox-it --run <profile-id>");
                std::process::exit(2);
            };
            // Single-instance rule, headless edition: no UI to prompt with, so
            // a conflict is a clear error instead of the GUI's stop-or-cancel.
            match sandbox_it_lib::conflicts::headless_launch_conflicts(&profile_id) {
                Ok(conflicts) if conflicts.is_empty() => {}
                Ok(conflicts) => {
                    let pids = conflicts
                        .iter()
                        .map(|c| c.pid.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    eprintln!(
                        "Another instance of {} is already running (pid {}). Close it first, or launch Sandbox-It from the GUI — it offers to stop the running copy and start the sandboxed one.",
                        conflicts[0].name,
                        pids
                    );
                    std::process::exit(1);
                }
                Err(err) => {
                    eprintln!("Could not check for running instances: {err}");
                    std::process::exit(1);
                }
            }
            let code = sandbox_it_lib::bridge::run_headless_profile(&profile_id);
            std::process::exit(code);
        }
    }

    sandbox_it_lib::run();
}
