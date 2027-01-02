use crate::{domain::{game::hours, store::Store}, App, AppState, Day, Game};
use slint::{ComponentHandle, Image, ModelRc, VecModel};
use std::{cell::RefCell, collections::HashMap};

// Covers already downloaded. Only the UI thread touches this.
thread_local! { pub static COVERS: RefCell<HashMap<u64, Image>> = RefCell::default(); }

pub fn show(ui: &App, s: &Store, filter: &str) {
    let f = filter.to_lowercase();
    let top = s.games.iter().map(|g| g.mins).max().unwrap_or(0).max(1) as f32;
    let games: Vec<Game> = s.games.iter().filter(|g| g.name.to_lowercase().contains(&f)).map(|g| Game {
        id: g.id as i32, name: g.name.as_str().into(), hours: hours(g.mins).into(),
        recent: if g.recent > 0 { format!("{} recently", hours(g.recent)).into() } else { "".into() },
        art: COVERS.with(|c| c.borrow().get(&g.id).cloned()).unwrap_or_default(),
        share: if g.mins > 0 { (g.mins as f32 / top).max(0.03) } else { 0.0 },
    }).collect();
    ui.set_games(ModelRc::new(VecModel::from(games)));
    let max = s.log.values().copied().max().unwrap_or(0).max(1);
    let days: Vec<Day> = s.log.iter().rev().take(30).map(|(d, m)| Day {
        label: d.as_str().into(), text: hours(*m).into(), share: *m as f32 / max as f32,
    }).collect();
    ui.set_days(ModelRc::new(VecModel::from(days)));
    let total: u64 = s.games.iter().map(|g| g.mins).sum();
    let unplayed = s.games.iter().filter(|g| g.mins == 0).count();
    let state = ui.global::<AppState>();
    state.set_recap(super::recap::text(s).into());
    state.set_total_hours(hours(total).into());
    state.set_game_count(s.games.len() as i32);
    state.set_unplayed(unplayed as i32);
    state.set_played((s.games.len() - unplayed) as f32 / s.games.len().max(1) as f32);
}
