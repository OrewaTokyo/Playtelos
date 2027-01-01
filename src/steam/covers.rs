use super::client::call;
use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::io::Read;

pub fn cover(id: u64) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let mut b = Vec::new();
    call(&format!("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{id}/header.jpg")).ok()?
        .into_reader().take(3_000_000).read_to_end(&mut b).ok()?;
    let i = image::load_from_memory(&b).ok()?.to_rgba8();
    Some(SharedPixelBuffer::clone_from_slice(i.as_raw(), i.width(), i.height()))
}
