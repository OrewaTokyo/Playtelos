use super::Shared;
use crate::{steam::client::SteamClient, App, AppState, Item};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::thread;

pub fn wire(ui: &App, store: Shared) {
    let w = ui.as_weak();
    ui.global::<AppState>().on_load_social(move |kind| {
        let state = w.unwrap();
        let state = state.global::<AppState>();
        state.set_social_kind(kind);
        state.set_social(ModelRc::default());
        state.set_social_note("Loading...".into());
        let (client, games) = {
            let s = store.lock().unwrap();
            // News follows what was played lately, then the most played.
            let mut games: Vec<_> = s.games.iter().collect();
            games.sort_by(|a, b| b.recent.cmp(&a.recent).then(b.mins.cmp(&a.mins)));
            (SteamClient::new(&s.id, &s.key), games.iter().take(5).map(|g| (g.id, g.name.clone())).collect::<Vec<_>>())
        };
        let w = w.clone();
        thread::spawn(move || {
            let result = match kind { 0 => client.friends(), 1 => client.wishlist(), _ => client.news(&games) };
            let _ = w.upgrade_in_event_loop(move |ui| {
                let state = ui.global::<AppState>();
                if state.get_social_kind() != kind { return; }
                match result {
                    Ok(items) => {
                        state.set_social_note(if items.is_empty() { "Nothing to show here yet." } else { "" }.into());
                        let rows: Vec<Item> = items.into_iter().map(|(title, detail, tag, hot)| Item {
                            title: title.into(), detail: detail.into(), tag: tag.into(), hot,
                        }).collect();
                        state.set_social(ModelRc::new(VecModel::from(rows)));
                    }
                    Err(e) => state.set_social_note(e.into()),
                }
            });
        });
    });
}
