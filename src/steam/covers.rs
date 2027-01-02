use super::client::call;
use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::io::Read;

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;

pub fn picture(url: &str) -> Option<Pixels> {
    if !url.starts_with("https://") { return None; }
    let mut b = Vec::new();
    call(url).ok()?.into_reader().take(3_000_000).read_to_end(&mut b).ok()?;
    let i = image::load_from_memory(&b).ok()?.to_rgba8();
    Some(SharedPixelBuffer::clone_from_slice(i.as_raw(), i.width(), i.height()))
}

/// Downloads several pictures at once, keeping their order.
pub fn pictures(urls: &[String]) -> Vec<Option<Pixels>> {
    std::thread::scope(|s| {
        let jobs: Vec<_> = urls.iter().map(|u| s.spawn(move || picture(u))).collect();
        jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
    })
}

pub fn cover(id: u64) -> Option<Pixels> {
    picture(&format!("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{id}/header.jpg"))
}
