use super::{view::show, Shared};
use crate::{data::storage::Storage, domain::store::Store, platform, update, App, AppState, Entry};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::thread;

// (group, title, detail, section, extra search words)
const ITEMS: [(&str, &str, &str, &str, &str); 8] = [
    ("ACCOUNT", "Account", "Sync, Steam sign-in, log out", "account", "api key steam id credentials"),
    ("ACCOUNT", "Backup and sync", "Move playtime history between devices", "backup", "export import copy paste"),
    ("SECURITY", "Privacy", "Screenshot protection", "privacy", "capture record secure"),
    ("ABOUT", "Updates", "Version and new releases", "updates", "check download"),
    ("ABOUT", "Credits", "Who and what made Playtelos", "credits", "slint rust license"),
    ("LEGAL", "Privacy policy", "What stays on your device", "privacy-doc", "data"),
    ("LEGAL", "Terms of use", "Rules for using Playtelos", "terms-doc", "legal"),
    ("LEGAL", "Security", "Protections and known limits", "security-doc", "vulnerability report"),
];

fn entries(query: &str) -> ModelRc<Entry> {
    let q = query.trim().to_lowercase();
    let mut last = "";
    let list: Vec<Entry> = ITEMS.iter()
        .filter(|i| format!("{} {} {} {}", i.0, i.1, i.2, i.4).to_lowercase().contains(&q))
        .map(|i| {
            let group = if i.0 == last { "" } else { i.0 };
            last = i.0;
            Entry { group: group.into(), title: i.1.into(), detail: i.2.into(), id: i.3.into() }
        })
        .collect();
    ModelRc::new(VecModel::from(list))
}

pub fn wire(ui: &App, store: Shared, storage: Storage) {
    let state = ui.global::<AppState>();
    state.set_version(env!("CARGO_PKG_VERSION").into());
    state.set_entries(entries(""));
    let w = ui.as_weak();
    state.on_open_doc(move |id| {
        let text = match id.as_str() {
            "privacy-doc" => include_str!("../../PRIVACY.md"),
            "terms-doc" => include_str!("../../TERMS.md"),
            "security-doc" => include_str!("../../SECURITY.md"),
            _ => "",
        };
        w.unwrap().global::<AppState>().set_doc(text.replace("## ", "").replace("# ", "").into());
    });
    state.on_secure_changed(platform::set_secure);

    let w = ui.as_weak();
    state.on_search(move |q| w.unwrap().global::<AppState>().set_entries(entries(&q)));

    let (w, s, st) = (ui.as_weak(), store.clone(), storage.clone());
    state.on_block_changed(move |on| {
        let mut data = s.lock().unwrap();
        data.block_screenshots = on;
        let _ = st.save(&data);
        w.unwrap().global::<AppState>().set_block_shots(on);
    });

    let w = ui.as_weak();
    state.on_logout(move || {
        let ui = w.unwrap();
        let mut data = store.lock().unwrap();
        *data = Store::default();
        storage.delete();
        show(&ui, &data, "");
        ui.set_exhibits(ModelRc::default());
        ui.set_selected("".into());
        let state = ui.global::<AppState>();
        state.set_section("".into());
        state.set_status("".into());
        state.set_block_shots(false);
        state.set_connected(false);
        state.set_social(ModelRc::default());
        state.set_social_kind(0);
        state.set_next_title("".into());
    });

    let w = ui.as_weak();
    state.on_check_update(move || {
        w.unwrap().global::<AppState>().set_update_msg("Checking...".into());
        let w = w.clone();
        thread::spawn(move || {
            let msg = update::check();
            let _ = w.upgrade_in_event_loop(move |ui| ui.global::<AppState>().set_update_msg(msg.into()));
        });
    });
}
