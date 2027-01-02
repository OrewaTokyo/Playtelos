use super::{view::show, Shared};
use crate::{data::storage::Storage, App, AppState};
use serde::{Deserialize, Serialize};
use slint::ComponentHandle;
use std::collections::BTreeMap;

/// Playtime history only. The API key is never part of a backup.
#[derive(Serialize, Deserialize)]
struct Backup { id: String, log: BTreeMap<String, u64>, plays: BTreeMap<String, BTreeMap<u64, u64>> }

pub fn wire(ui: &App, store: Shared, storage: Storage) {
    let state = ui.global::<AppState>();
    let s = store.clone();
    state.on_export_backup(move || {
        let s = s.lock().unwrap();
        let b = Backup { id: s.id.clone(), log: s.log.clone(), plays: s.plays.clone() };
        serde_json::to_string(&b).unwrap_or_default().into()
    });
    let w = ui.as_weak();
    state.on_import_backup(move |text| {
        let ui = w.unwrap();
        let state = ui.global::<AppState>();
        let mut s = store.lock().unwrap();
        let note = match serde_json::from_str::<Backup>(text.trim()) {
            Err(_) => "That isn't a Playtelos backup.",
            Ok(b) if b.id != s.id => "This backup belongs to another Steam account.",
            Ok(b) => {
                // Keep the larger number, so importing twice never counts twice.
                for (day, m) in b.log { let v = s.log.entry(day).or_default(); *v = (*v).max(m); }
                for (month, games) in b.plays {
                    let mine = s.plays.entry(month).or_default();
                    for (app, m) in games { let v = mine.entry(app).or_default(); *v = (*v).max(m); }
                }
                if storage.save(&s) { "Backup merged." } else { "Merged, but couldn't save." }
            }
        };
        show(&ui, &s, "");
        state.set_backup_note(note.into());
    });
}
