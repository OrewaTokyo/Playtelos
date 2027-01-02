mod backup;
mod insight;
mod recap;
mod share;
mod library;
mod museum;
mod settings;
mod social;
mod sync;
mod view;

use crate::{data::storage::Storage, domain::store::Store, platform, App, AppState};
use slint::ComponentHandle;
use std::{path::PathBuf, sync::{Arc, Mutex}};

type Shared = Arc<Mutex<Store>>;

pub fn run(dir: PathBuf) {
    let storage = Storage::open(dir);
    let (store, damaged) = storage.load();
    let ui = App::new().unwrap();
    let state = ui.global::<AppState>();
    state.set_connected(!store.key.is_empty());
    state.set_saved_id(store.id.as_str().into());
    if damaged { state.set_status("Saved data failed its integrity check. Please sign in again.".into()); }
    state.set_block_shots(store.block_screenshots);
    platform::set_secure(store.key.is_empty() || store.block_screenshots);
    view::show(&ui, &store, "");
    museum::load(ui.as_weak(), store.games.clone(), store.id.clone(), store.key.clone());
    let store: Shared = Arc::new(Mutex::new(store));
    sync::wire(&ui, store.clone(), storage.clone());
    backup::wire(&ui, store.clone(), storage.clone());
    share::wire(&ui);
    settings::wire(&ui, store.clone(), storage);
    social::wire(&ui, store.clone());
    library::wire(&ui, store);
    ui.run().unwrap();
}
