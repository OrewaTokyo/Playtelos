use super::{insight, view::COVERS, view::show, Shared};
use crate::{steam::{client::SteamClient, covers::pictures}, Ach, App, AppState};
use slint::{ComponentHandle, Image, Model, ModelRc, VecModel};
use std::thread;

pub fn wire(ui: &App, store: Shared) {
    let (w, s) = (ui.as_weak(), store.clone());
    ui.on_search(move |f| show(&w.unwrap(), &s.lock().unwrap(), &f));

    let (w, s) = (ui.as_weak(), store.clone());
    ui.on_open(move |app, name| {
        let ui = w.unwrap();
        ui.set_selected_id(app);
        ui.global::<AppState>().set_ach_ratio(0.0);
        let art = COVERS.with(|c| c.borrow().get(&(app as u64)).cloned()).unwrap_or_default();
        ui.global::<AppState>().set_accent(insight::accent(&art));
        ui.global::<AppState>().set_lines("".into());
        ui.set_selected(name);
        ui.set_progress("Loading achievements...".into());
        ui.set_achs(ModelRc::default());
        let (id, key) = { let st = s.lock().unwrap(); (st.id.clone(), st.key.clone()) };
        let w = w.clone();
        thread::spawn(move || {
            let res = SteamClient::new(&id, &key).achievements(app);
            let urls: Vec<String> = res.as_ref().map(|r| r.0.iter().map(|a| a.4.clone()).collect()).unwrap_or_default();
            let _ = w.upgrade_in_event_loop(move |ui| {
                if ui.get_selected_id() != app { return; }
                match res {
                    Ok((list, done)) => {
                        ui.set_progress(format!("{done} of {} unlocked", list.len()).into());
                        ui.global::<AppState>().set_ach_ratio(done as f32 / list.len().max(1) as f32);
                        let (pos, lines) = insight::sky(list.len(), done);
                        ui.global::<AppState>().set_lines(lines.into());
                        let v: Vec<Ach> = list.into_iter().zip(pos).map(|((ok, p, n, d, _), (sx, sy))| Ach {
                            sx, sy,
                            done: ok, name: n.into(), info: d.into(), rarity: format!("{p:.1}%").into(),
                            tier: if p < 5.0 { 2 } else if p < 20.0 { 1 } else { 0 }, icon: Image::default(),
                        }).collect();
                        ui.set_achs(ModelRc::new(VecModel::from(v)));
                    }
                    Err(e) => ui.set_progress(e.into()),
                }
            });
            // Badge pictures arrive in small batches so the list shows at once.
            for (n, batch) in urls.chunks(8).enumerate() {
                let found = pictures(batch);
                let _ = w.upgrade_in_event_loop(move |ui| {
                    if ui.get_selected_id() != app { return; }
                    let rows = ui.get_achs();
                    for (i, art) in found.into_iter().enumerate() {
                        if let (Some(mut row), Some(art)) = (rows.row_data(n * 8 + i), art) {
                            row.icon = Image::from_rgba8(art);
                            rows.set_row_data(n * 8 + i, row);
                        }
                    }
                });
            }
        });
    });
}
