use super::view::COVERS;
use crate::{domain::game::{hours, G}, steam::covers::cover, App, Exhibit};
use slint::{Image, Model, ModelRc, VecModel, Weak};
use std::thread;

/// Downloads cover art for the top games, then fills the library and the museum.
pub fn load(ui: Weak<App>, games: Vec<G>) {
    thread::spawn(move || {
        let items: Vec<_> = games.into_iter().take(40).map(|g| (cover(g.id), g)).collect();
        let _ = ui.upgrade_in_event_loop(move |ui| {
            let mut halls = Vec::new();
            for (art, g) in items {
                let art = art.map(Image::from_rgba8).unwrap_or_default();
                COVERS.with(|c| c.borrow_mut().insert(g.id, art.clone()));
                if g.mins > 0 && halls.len() < 12 {
                    halls.push(Exhibit { name: g.name.into(), hours: hours(g.mins).into(), art });
                }
            }
            ui.set_exhibits(ModelRc::new(VecModel::from(halls)));
            let rows = ui.get_games();
            for i in 0..rows.row_count() {
                if let Some(mut row) = rows.row_data(i) {
                    if let Some(art) = COVERS.with(|c| c.borrow().get(&(row.id as u64)).cloned()) {
                        row.art = art;
                        rows.set_row_data(i, row);
                    }
                }
            }
        });
    });
}
