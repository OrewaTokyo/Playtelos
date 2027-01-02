use crate::domain::{game::G, store::Store};
use std::collections::HashMap;

impl Store {
    /// Replaces the library and logs the playtime gained since the last sync.
    pub fn apply_sync(&mut self, id: String, key: String, games: Vec<G>) {
        if self.id != id { self.games.clear(); self.log.clear(); self.plays.clear(); }
        let old: HashMap<u64, u64> = self.games.iter().map(|g| (g.id, g.mins)).collect();
        if !old.is_empty() {
            let gained: u64 = games.iter().filter_map(|g| old.get(&g.id).map(|o| g.mins.saturating_sub(*o))).sum();
            let now = chrono::Local::now();
            *self.log.entry(now.format("%Y-%m-%d").to_string()).or_default() += gained;
            let month = self.plays.entry(now.format("%Y-%m").to_string()).or_default();
            for g in &games {
                let extra = old.get(&g.id).map_or(0, |o| g.mins.saturating_sub(*o));
                if extra > 0 { *month.entry(g.id).or_default() += extra; }
            }
        }
        self.id = id;
        self.key = key;
        self.games = games;
    }
}
