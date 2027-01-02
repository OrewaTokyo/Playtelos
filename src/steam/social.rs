use super::client::{json, SteamClient};
use serde_json::Value;

/// (title, detail, tag, highlight)
pub type Item = (String, String, String, bool);
const API: &str = "https://api.steampowered.com";

fn list(v: &Value) -> &[Value] { v.as_array().map(Vec::as_slice).unwrap_or_default() }
fn str_of(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }

impl SteamClient {
    pub fn friends(&self) -> Result<Vec<Item>, String> {
        let v = json(&format!("{API}/ISteamUser/GetFriendList/v1/?key={}&steamid={}&relationship=friend", self.key, self.id))
            .map_err(|_| "Your friend list is private or Steam is unavailable.".to_string())?;
        let ids: Vec<String> = list(&v["friendslist"]["friends"]).iter().map(|f| str_of(&f["steamid"])).take(100).collect();
        if ids.is_empty() { return Ok(Vec::new()); }
        let v = json(&format!("{API}/ISteamUser/GetPlayerSummaries/v2/?key={}&steamids={}", self.key, ids.join(",")))?;
        let mut out: Vec<(u8, Item)> = list(&v["response"]["players"]).iter().map(|p| {
            let game = str_of(&p["gameextrainfo"]);
            let online = p["personastate"].as_u64().unwrap_or(0) > 0;
            let (rank, detail, tag) = if !game.is_empty() { (0, format!("Playing {game}"), "IN GAME") }
                else if online { (1, "Online".to_string(), "ONLINE") } else { (2, "Offline".to_string(), "") };
            (rank, (str_of(&p["personaname"]), detail, tag.to_string(), rank == 0))
        }).collect();
        out.sort_by_key(|f| f.0);
        Ok(out.into_iter().map(|f| f.1).collect())
    }

    pub fn wishlist(&self) -> Result<Vec<Item>, String> {
        let v = json(&format!("{API}/IWishlistService/GetWishlist/v1/?key={}&steamid={}", self.key, self.id))?;
        let mut wanted = list(&v["response"]["items"]).to_vec();
        wanted.sort_by_key(|i| i["priority"].as_u64().filter(|p| *p > 0).unwrap_or(u64::MAX));
        let ids: Vec<u64> = wanted.iter().filter_map(|i| i["appid"].as_u64()).take(15).collect();
        let found: Vec<Option<Item>> = std::thread::scope(|s| {
            let jobs: Vec<_> = ids.iter().map(|id| s.spawn(move || {
                let v = json(&format!("https://store.steampowered.com/api/appdetails?appids={id}&filters=basic,price_overview")).ok()?;
                let data = &v[id.to_string()]["data"];
                let price = &data["price_overview"];
                let off = price["discount_percent"].as_u64().unwrap_or(0);
                let cost = price["final_formatted"].as_str().unwrap_or("No price listed").to_string();
                let tag = if off > 0 { format!("-{off}%") } else { String::new() };
                Some((data["name"].as_str()?.to_string(), cost, tag, off > 0))
            })).collect();
            jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
        });
        let mut out: Vec<Item> = found.into_iter().flatten().collect();
        out.sort_by_key(|i| !i.3);
        Ok(out)
    }

    pub fn news(&self, games: &[(u64, String)]) -> Result<Vec<Item>, String> {
        let mut all: Vec<(u64, Item)> = Vec::new();
        for (app, game) in games {
            let Ok(v) = json(&format!("{API}/ISteamNews/GetNewsForApp/v2/?appid={app}&count=3&maxlength=1")) else { continue };
            for n in list(&v["appnews"]["newsitems"]) {
                let date = n["date"].as_u64().unwrap_or(0);
                let day = chrono::DateTime::from_timestamp(date as i64, 0).map(|d| d.format("%d %b %Y").to_string()).unwrap_or_default();
                all.push((date, (str_of(&n["title"]), game.clone(), day, false)));
            }
        }
        all.sort_by(|a, b| b.0.cmp(&a.0));
        Ok(all.into_iter().map(|n| n.1).collect())
    }
}
