// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if overture_orchestra_lib::statusline_main() || overture_orchestra_lib::signal_main() {
        return;
    }
    if let Some(code) = overture_orchestra_lib::check_plan_main() {
        std::process::exit(code);
    }
    overture_orchestra_lib::run()
}
