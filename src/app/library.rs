use super::{view::show, Shared};
use crate::{steam::client::SteamClient, Ach, App};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::thread;

pub fn wire(ui: &App, store: Shared) {
    let (w, s) = (ui.as_weak(), store.clone());
    ui.on_search(move |f| show(&w.unwrap(), &s.lock().unwrap(), &f));

    let (w, s) = (ui.as_weak(), store.clone());
    ui.on_open(move |app, name| {
        let ui = w.unwrap();
        ui.set_selected_id(app);
        ui.set_selected(name);
        ui.set_progress("Loading achievements...".into());
        ui.set_achs(ModelRc::default());
        let (id, key) = { let st = s.lock().unwrap(); (st.id.clone(), st.key.clone()) };
        let w = w.clone();
        thread::spawn(move || {
            let res = SteamClient::new(&id, &key).achievements(app);
            let _ = w.upgrade_in_event_loop(move |ui| {
                if ui.get_selected_id() != app { return; }
                match res {
                    Ok((list, done)) => {
                        ui.set_progress(format!("{done} of {} unlocked", list.len()).into());
                        let v: Vec<Ach> = list.into_iter().map(|(ok, p, n, d)| Ach {
                            done: ok, name: n.into(), info: d.into(), rarity: format!("{p:.1}% of players").into(),
                        }).collect();
                        ui.set_achs(ModelRc::new(VecModel::from(v)));
                    }
                    Err(e) => ui.set_progress(e.into()),
                }
            });
        });
    });
}
