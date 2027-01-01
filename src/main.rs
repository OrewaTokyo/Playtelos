#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    let base = std::env::var("APPDATA").or_else(|_| std::env::var("HOME")).unwrap_or(".".into());
    playtelos::run(std::path::Path::new(&base).join("Playtelos"));
}
