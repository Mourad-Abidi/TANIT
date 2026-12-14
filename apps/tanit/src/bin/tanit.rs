//! The `tanit` program: the desktop app in [`tanit::run`].

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    tanit::run()
}
