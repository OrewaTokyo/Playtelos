use super::{museum, view::show, Shared};
use crate::{data::storage::Storage, steam::client::SteamClient, App, AppState};
use slint::ComponentHandle;
use std::thread;

pub fn wire(ui: &App, store: Shared, storage: Storage) {
    let (w, s) = (ui.as_weak(), store.clone());
    ui.global::<AppState>().on_sync(move |id, key| {
        let (mut id, mut key) = (id.trim().to_string(), key.trim().to_string());
        let ui = w.unwrap();
        {
            // Empty fields mean "use what is saved".
            let st = s.lock().unwrap();
            if id.is_empty() { id = st.id.clone(); }
            if key.is_empty() { key = st.key.clone(); }
        }
        if id.len() != 17 || !id.chars().all(|c| c.is_ascii_digit()) || key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric()) {
            ui.global::<AppState>().set_status("Enter your 17-digit Steam ID and your API key.".into());
            return;
        }
        ui.global::<AppState>().set_busy(true);
        ui.global::<AppState>().set_status("Syncing...".into());
        let (w, s, storage) = (w.clone(), s.clone(), storage.clone());
        thread::spawn(move || {
            let res = SteamClient::new(&id, &key).owned_games().map(|games| {
                let mut st = s.lock().unwrap();
                st.apply_sync(id, key, games);
                let saved = storage.save(&st);
                (st.clone(), saved)
            });
            let w2 = w.clone();
            let _ = w.upgrade_in_event_loop(move |ui| {
                ui.global::<AppState>().set_busy(false);
                match res {
                    Ok((st, saved)) => {
                        ui.global::<AppState>().set_status(if saved { "Synced." } else { "Synced, but couldn't save to this device." }.into());
                        ui.global::<AppState>().set_saved_id(st.id.as_str().into());
                        ui.global::<AppState>().set_connected(true);
                        show(&ui, &st, "");
                        museum::load(w2, st.games, st.id, st.key);
                    }
                    Err(e) => ui.global::<AppState>().set_status(e.into()),
                }
            });
        });
    });
}
