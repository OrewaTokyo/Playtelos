use slint::{Color, Image};

/// The cover's most vivid colour, brightened enough to read on a dark page.
pub fn accent(art: &Image) -> Color {
    let (mut sum, mut weight) = ([0.0f32; 3], 0.0f32);
    if let Some(px) = art.to_rgba8() {
        for p in px.as_slice() {
            let rgb = [p.r as f32, p.g as f32, p.b as f32];
            let vivid = rgb.iter().cloned().fold(0.0, f32::max) - rgb.iter().cloned().fold(255.0, f32::min);
            let k = vivid * vivid;
            for i in 0..3 { sum[i] += rgb[i] * k; }
            weight += k;
        }
    }
    if weight == 0.0 { return Color::from_rgb_u8(0x16, 0xcf, 0xff); }
    let c = sum.map(|v| v / weight);
    let boost = 235.0 / c.iter().cloned().fold(1.0, f32::max);
    let [r, g, b] = c.map(|v| (v * boost).min(255.0) as u8);
    Color::from_rgb_u8(r, g, b)
}

/// Star positions on a golden spiral, plus lines joining unlocked stars (they come first in the list).
pub fn sky(total: usize, done: usize) -> (Vec<(f32, f32)>, String) {
    let pos: Vec<(f32, f32)> = (0..total).map(|i| {
        let (a, r) = (i as f32 * 2.39996, ((i as f32 + 0.5) / total as f32).sqrt() * 0.46);
        (0.5 + r * a.cos(), 0.5 + r * a.sin())
    }).collect();
    let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2);
    let lines = (1..done).map(|i| {
        let near = (0..i).min_by(|&a, &b| far(pos[a], pos[i]).total_cmp(&far(pos[b], pos[i]))).unwrap_or(0);
        format!("M {} {} L {} {} ", pos[i].0 * 100.0, pos[i].1 * 100.0, pos[near].0 * 100.0, pos[near].1 * 100.0)
    }).collect();
    (pos, lines)
}
