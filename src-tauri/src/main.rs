// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if overture_orchestra_lib::statusline_main() {
        return;
    }
    overture_orchestra_lib::run()
}
