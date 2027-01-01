use crate::{domain::game::{hours, G}, steam::covers::cover, App, Exhibit};
use slint::{Image, ModelRc, VecModel, Weak};
use std::thread;

pub fn load(ui: Weak<App>, games: Vec<G>) {
    thread::spawn(move || {
        let items: Vec<_> = games.into_iter().filter(|g| g.mins > 0).take(12).map(|g| (cover(g.id), g)).collect();
        let _ = ui.upgrade_in_event_loop(move |ui| {
            let v: Vec<Exhibit> = items.into_iter().map(|(art, g)| Exhibit {
                name: g.name.into(), hours: hours(g.mins).into(),
                art: art.map(Image::from_rgba8).unwrap_or_default(),
            }).collect();
            ui.set_exhibits(ModelRc::new(VecModel::from(v)));
        });
    });
}
