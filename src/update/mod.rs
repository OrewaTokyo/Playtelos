use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/OrewaTokyo/Playtelos/releases/latest";

fn parts(v: &str) -> Vec<u32> { v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect() }

pub fn check() -> String {
    let now = env!("CARGO_PKG_VERSION");
    match ureq::get(LATEST).set("User-Agent", "Playtelos").timeout(Duration::from_secs(15)).call() {
        Ok(r) => match r.into_json::<serde_json::Value>().ok().and_then(|v| v["tag_name"].as_str().map(String::from)) {
            Some(t) if parts(&t) > parts(now) => format!("{t} is out. Get it at github.com/OrewaTokyo/Playtelos/releases"),
            Some(_) => "You're up to date.".into(),
            None => "Unreadable reply from GitHub.".into(),
        },
        Err(ureq::Error::Status(404, _)) => "No releases published yet.".into(),
        Err(_) => "Couldn't check. Try again later.".into(),
    }
}
