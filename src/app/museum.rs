use super::view::COVERS;
use crate::{domain::game::{hours, G}, steam::{client::SteamClient, covers::{cover, pictures}}, App, Exhibit};
use slint::{Image, Model, ModelRc, VecModel, Weak};
use std::thread;

/// Downloads cover art for the top games, then fills the library and the museum.
pub fn load(ui: Weak<App>, games: Vec<G>, id: String, key: String) {
    thread::spawn(move || {
        let top: Vec<u64> = games.iter().filter(|g| g.mins > 0).take(12).map(|g| g.id).collect();
        let items: Vec<_> = games.into_iter().take(40).map(|g| (cover(g.id), g)).collect();
        let first = ui.upgrade_in_event_loop(move |ui| {
            let mut halls = Vec::new();
            for (art, g) in items {
                let art = art.map(Image::from_rgba8).unwrap_or_default();
                COVERS.with(|c| c.borrow_mut().insert(g.id, art.clone()));
                if g.mins > 0 && halls.len() < 12 {
                    halls.push(Exhibit { id: g.id as i32, name: g.name.into(), hours: hours(g.mins).into(), art, ..Default::default() });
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
        if first.is_err() { return; }
        // Then hang the five rarest unlocked badges under each exhibit, one hall at a time.
        let client = SteamClient::new(&id, &key);
        for app in top {
            let Ok((list, done)) = client.achievements(app as i32) else { continue };
            let total = list.len();
            let urls: Vec<String> = list.into_iter().filter(|a| a.0).take(5).map(|a| a.4).collect();
            let found = pictures(&urls);
            let _ = ui.upgrade_in_event_loop(move |ui| {
                let halls = ui.get_exhibits();
                for i in 0..halls.row_count() {
                    let Some(mut hall) = halls.row_data(i) else { continue };
                    if hall.id != app as i32 { continue; }
                    hall.count = format!("{done}/{total} badges").into();
                    let badges: Vec<Image> = found.iter().flatten().cloned().map(Image::from_rgba8).collect();
                    hall.badges = ModelRc::new(VecModel::from(badges));
                    halls.set_row_data(i, hall);
                }
            });
        }
    });
}
