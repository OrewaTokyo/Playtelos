use super::client::{json, SteamClient};
use crate::domain::game::G;

impl SteamClient {
pub fn owned_games(&self) -> Result<Vec<G>, String> {
    let (id, key) = (&self.id, &self.key);
    let v = json(&format!("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?key={key}&steamid={id}&include_appinfo=1&include_played_free_games=1"))?;
    let list = v["response"]["games"].as_array().ok_or("No games returned. Check your Steam ID and privacy settings.")?;
    let mut games: Vec<G> = list.iter().map(|g| G {
        id: g["appid"].as_u64().unwrap_or(0),
        name: g["name"].as_str().unwrap_or("Unknown game").into(),
        mins: g["playtime_forever"].as_u64().unwrap_or(0),
        recent: g["playtime_2weeks"].as_u64().unwrap_or(0),
    }).collect();
    games.sort_by(|a, b| b.mins.cmp(&a.mins));
    Ok(games)
}
}
