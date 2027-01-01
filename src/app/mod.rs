mod library;
mod museum;
mod sync;
mod view;

use crate::{data::storage::Storage, domain::store::Store, App};
use slint::ComponentHandle;
use std::{path::PathBuf, sync::{Arc, Mutex}};

type Shared = Arc<Mutex<Store>>;

pub fn run(dir: PathBuf) {
    let storage = Storage::open(dir);
    let store = storage.load();
    let ui = App::new().unwrap();
    ui.set_steam_id(store.id.as_str().into());
    ui.set_api_key(store.key.as_str().into());
    view::show(&ui, &store, "");
    museum::load(ui.as_weak(), store.games.clone());
    let store: Shared = Arc::new(Mutex::new(store));
    sync::wire(&ui, store.clone(), storage);
    library::wire(&ui, store);
    ui.run().unwrap();
}
