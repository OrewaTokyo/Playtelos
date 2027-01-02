use serde_json::Value;
use std::time::Duration;

pub struct SteamClient { pub(super) id: String, pub(super) key: String }

impl SteamClient {
    pub fn new(id: &str, key: &str) -> Self { Self { id: id.into(), key: key.into() } }
}

// Errors never include the URL, because the URL holds the API key.
pub(super) fn call(url: &str) -> Result<ureq::Response, String> {
    if !allowed(url) { return Err("Blocked an address that isn't Steam's.".into()); }
    // Redirects stay off so a key can never be forwarded elsewhere.
    ureq::AgentBuilder::new().redirects(0).build().get(url).timeout(Duration::from_secs(20)).call().map_err(|e| match e {
        ureq::Error::Status(c, _) => format!("Steam refused the request ({c}). Check your key and privacy settings."),
        _ => "Couldn't reach Steam. Check your connection.".into(),
    })
}
pub(super) fn json(url: &str) -> Result<Value, String> {
    call(url)?.into_json().map_err(|_| "Steam sent an unreadable reply.".into())
}

fn allowed(url: &str) -> bool {
    let host = url.strip_prefix("https://").and_then(|r| r.split(['/', '?']).next()).unwrap_or("");
    host.ends_with(".steampowered.com") || host.ends_with(".steamstatic.com") || host == "steamcdn-a.akamaihd.net"
}
