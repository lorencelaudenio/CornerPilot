#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#[cfg(not(windows))]
fn main() { eprintln!("Corner Pilot requires Windows."); }

#[cfg(windows)]
mod app;
#[cfg(windows)]
fn main() { app::run(); }
