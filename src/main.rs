#![cfg_attr(windows, windows_subsystem = "windows")]
mod animation;
mod config;
mod game_cursor;
mod ui_text;
mod ui_packs;
mod net;
mod input;
mod render;
#[cfg(windows)]
mod win;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod sound;
#[cfg(windows)]
fn main() { settings::run(); }
#[cfg(not(windows))]
fn main() { eprintln!("pet-cursor requires Windows 10/11. Core unit tests can run elsewhere."); }
