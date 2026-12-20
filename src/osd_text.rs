//! RTSS-style text: bold glyphs with a dark outline, readable on any background.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui;

const BOLD_FONT_FILE: &str = "consolab.ttf";
const BOLD_FONT_NAME: &str = "osd-bold";

const OUTLINE_DIRECTIONS: [(f32, f32); 8] = [
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
    (-1.0, 0.0),
    (1.0, 0.0),
    (-1.0, 1.0),
    (0.0, 1.0),
    (1.0, 1.0),
];

/// Uses the system's bold Consolas; keeps egui's default font if it is missing.
pub(crate) fn install_bold_font(ctx: &egui::Context) {
    let Some(font_bytes) =
        system_fonts_dir().and_then(|dir| std::fs::read(dir.join(BOLD_FONT_FILE)).ok())
    else {
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        BOLD_FONT_NAME.to_owned(),
        egui::FontData::from_owned(font_bytes),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, BOLD_FONT_NAME.to_owned());
    ctx.set_fonts(fonts);
}

fn system_fonts_dir() -> Option<PathBuf> {
    std::env::var_os("WINDIR").map(|windir| PathBuf::from(windir).join("Fonts"))
}

pub(crate) fn outlined_label(
    ui: &mut egui::Ui,
    text: String,
    font_size: f32,
    color: egui::Color32,
) {
    let galley = ui.painter().layout_no_wrap(
        text,
        egui::FontId::proportional(font_size),
        egui::Color32::PLACEHOLDER,
    );
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    let outline_color = egui::Color32::from_black_alpha(color.a());
    let width = outline_width(font_size);

    for (dx, dy) in OUTLINE_DIRECTIONS {
        let offset = egui::vec2(dx, dy) * width;
        ui.painter()
            .galley(rect.min + offset, Arc::clone(&galley), outline_color);
    }
    ui.painter().galley(rect.min, galley, color);
}

fn outline_width(font_size: f32) -> f32 {
    (font_size / 14.0).max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_is_at_least_one_pixel_for_small_fonts() {
        assert_eq!(outline_width(6.0), 1.0);
    }

    #[test]
    fn outline_scales_with_large_fonts() {
        assert_eq!(outline_width(28.0), 2.0);
    }
}
