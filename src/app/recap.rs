use crate::domain::{game::hours, store::Store};
use chrono::{Days, Local};

pub fn text(s: &Store) -> String {
    let today = Local::now().date_naive();
    let week_start = today.checked_sub_days(Days::new(6)).unwrap_or(today).format("%Y-%m-%d").to_string();
    let month = today.format("%Y-%m").to_string();
    let week: u64 = s.log.range(week_start..).map(|d| *d.1).sum();
    let days: Vec<u64> = s.log.iter().filter(|(d, m)| d.starts_with(&month) && **m > 0).map(|d| *d.1).collect();
    let top = s.plays.get(&month).and_then(|g| g.iter().max_by_key(|g| *g.1));
    let top = top.and_then(|(id, m)| s.games.iter().find(|g| g.id == *id).map(|g| format!("{} ({})", g.name, hours(*m))));
    format!("Last 7 days: {}\nThis month: {} across {} sync days\nTop game this month: {}",
        hours(week), hours(days.iter().sum()), days.len(), top.unwrap_or_else(|| "none yet".into()))
}
