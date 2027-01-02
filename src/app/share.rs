use crate::{platform, App, AppState};
use slint::ComponentHandle;

fn png(ui: &App) -> Option<Vec<u8>> {
    let shot = ui.window().take_snapshot().ok()?;
    let mut out = std::io::Cursor::new(Vec::new());
    image::write_buffer_with_format(&mut out, shot.as_bytes(), shot.width(), shot.height(), image::ExtendedColorType::Rgba8, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

pub fn wire(ui: &App) {
    let w = ui.as_weak();
    ui.global::<AppState>().on_share_image(move || {
        let ui = w.unwrap();
        let state = ui.global::<AppState>();
        // Hide the buttons while the card is captured.
        state.set_capturing(true);
        let shot = png(&ui);
        state.set_capturing(false);
        let name = format!("playtelos_{}.png", chrono::Local::now().timestamp());
        let note = match shot {
            Some(bytes) => platform::share_image(&bytes, &name),
            None => "Couldn't capture the card.",
        };
        state.set_share_note(note.into());
    });
}
