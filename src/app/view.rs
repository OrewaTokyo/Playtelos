use crate::{domain::{game::hours, store::Store}, App, Day, Game};
use slint::{ModelRc, VecModel};

pub fn show(ui: &App, s: &Store, filter: &str) {
    let f = filter.to_lowercase();
    let games: Vec<Game> = s.games.iter().filter(|g| g.name.to_lowercase().contains(&f)).map(|g| Game {
        id: g.id as i32, name: g.name.as_str().into(), hours: hours(g.mins).into(),
        recent: if g.recent > 0 { format!("{} in 2 weeks", hours(g.recent)).into() } else { "".into() },
    }).collect();
    ui.set_games(ModelRc::new(VecModel::from(games)));
    let max = s.log.values().copied().max().unwrap_or(0).max(1);
    let days: Vec<Day> = s.log.iter().rev().take(30).map(|(d, m)| Day {
        label: d.as_str().into(), text: hours(*m).into(), share: *m as f32 / max as f32,
    }).collect();
    ui.set_days(ModelRc::new(VecModel::from(days)));
    let total: u64 = s.games.iter().map(|g| g.mins).sum();
    let unplayed = s.games.iter().filter(|g| g.mins == 0).count();
    ui.set_summary(format!("{} games, {}, {} never played", s.games.len(), hours(total), unplayed).into());
}
