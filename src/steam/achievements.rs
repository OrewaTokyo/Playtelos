use super::client::{json, SteamClient};
use crate::domain::achievement::Achievement;
use std::collections::HashMap;

impl SteamClient {
// Unlocked first (rarest on top), then locked (easiest on top).
pub fn achievements(&self, app: i32) -> Result<(Vec<Achievement>, usize), String> {
    let (id, key) = (&self.id, &self.key);
    let v = json(&format!("https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v1/?key={key}&steamid={id}&appid={app}&l=english"))
        .map_err(|_| "No achievements available for this game, or game details are private.".to_string())?;
    let list = v["playerstats"]["achievements"].as_array().ok_or("This game has no achievements.")?;
    let mut rare = HashMap::new();
    if let Ok(g) = json(&format!("https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/?gameid={app}")) {
        for a in g["achievementpercentages"]["achievements"].as_array().into_iter().flatten() {
            let p = a["percent"].as_f64().or_else(|| a["percent"].as_str().and_then(|s| s.parse().ok()));
            if let (Some(n), Some(p)) = (a["name"].as_str(), p) { rare.insert(n.to_string(), p); }
        }
    }
        let mut icons = HashMap::new();
        if let Ok(s) = json(&format!("https://api.steampowered.com/ISteamUserStats/GetSchemaForGame/v2/?key={key}&appid={app}&l=english")) {
            for a in s["game"]["availableGameStats"]["achievements"].as_array().into_iter().flatten() {
                let url = |f: &str| a[f].as_str().unwrap_or("").replace("http://", "https://");
                if let Some(n) = a["name"].as_str() { icons.insert(n.to_string(), (url("icon"), url("icongray"))); }
            }
        }
        let mut out: Vec<_> = list.iter().map(|a| (
        a["achieved"].as_u64() == Some(1),
        rare.get(a["apiname"].as_str().unwrap_or("")).copied().unwrap_or(0.0),
        a["name"].as_str().unwrap_or("Hidden").to_string(),
        a["description"].as_str().filter(|d| !d.is_empty()).unwrap_or("Secret achievement").to_string(),
            icons.get(a["apiname"].as_str().unwrap_or("")).map(|i| if a["achieved"].as_u64() == Some(1) { i.0.clone() } else { i.1.clone() }).unwrap_or_default(),
    )).collect();
    out.sort_by(|a, b| b.0.cmp(&a.0).then(if a.0 { a.1.total_cmp(&b.1) } else { b.1.total_cmp(&a.1) }));
    let done = out.iter().filter(|a| a.0).count();
    Ok((out, done))
}
}
