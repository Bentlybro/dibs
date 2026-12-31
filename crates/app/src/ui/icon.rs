use egui::{IconData, ViewportBuilder};

pub fn viewport() -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title("dibs")
        // We draw our own; see `window`.
        .with_decorations(false)
        .with_app_id("dibs")
        .with_inner_size([1480.0, 860.0])
        .with_min_inner_size([900.0, 480.0])
        .with_icon(icon())
}

/// The same picture as in the .exe; `scripts/icon.py` draws both.
fn icon() -> IconData {
    let png = image::load_from_memory(include_bytes!("../../assets/dibs.png")).expect("the icon is a PNG").into_rgba8();
    let (width, height) = png.dimensions();
    IconData { rgba: png.into_raw(), width, height }
}
