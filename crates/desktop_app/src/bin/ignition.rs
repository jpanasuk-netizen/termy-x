#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
//! Standalone Ignition window, for a shortcut that should open the desk
//! directly. The installed app is `termy`: it launches as the terminal,
//! and the side buttons open Termy X and dock Ignition in that same window.
//! This binary is not a second product and is not part of the installer.
//!
//! ```sh
//! cargo run -p termy --bin ignition
//! ```
//!
//! A live run uses `opencli` on PATH. The packaged CLI name is `termy-xcli`,
//! never `x.exe`. Each person signs into X on their own machine.

fn main() {
    termy::trends_desk::run_standalone();
}
