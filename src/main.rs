#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod color;
mod config;
mod monitors;
mod osd_text;
mod overlay_window;
mod sampler;
mod tray;

use eframe::{egui, App};

use crate::app::{
    compute_window_size, primary_work_area_bottom_left, primary_work_area_bottom_right, OverlayApp,
    POSITION_MARGIN_PX,
};
use crate::config::{load_from_exe_dir, Anchor, OverlayConfig, StartupPosition};
use crate::monitors::{enumerate_work_areas, is_on_any_work_area, WindowRect};

fn main() -> eframe::Result<()> {
    let config = load_from_exe_dir();

    let window_size = compute_window_size(config.font_size);
    let position = resolve_position(&config, window_size);

    let viewport = egui::ViewportBuilder::default()
        .with_decorations(false)
        .with_resizable(false)
        .with_inner_size(window_size)
        .with_position(position)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_transparent(true)
        .with_taskbar(false)
        .with_active(false)
        // A click-through window receives no mouse input, so it could not be dragged.
        .with_mouse_passthrough(!config.draggable);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "cpu-mem-overlay",
        options,
        Box::new(move |cc| {
            osd_text::install_bold_font(&cc.egui_ctx);
            overlay_window::enforce_overlay_behavior(cc);
            let tray_icon = tray::create_tray_icon(cc.egui_ctx.clone())?;
            Ok(Box::new(OverlayApp::new(config, tray_icon)) as Box<dyn App>)
        }),
    )
}

fn resolve_position(config: &OverlayConfig, window_size: egui::Vec2) -> egui::Pos2 {
    match config.anchor {
        Anchor::VirtualScreen { x, y } => {
            let candidate = WindowRect {
                left: x,
                top: y,
                right: x + window_size.x.round() as i32,
                bottom: y + window_size.y.round() as i32,
            };
            if is_on_any_work_area(candidate, &enumerate_work_areas()) {
                egui::pos2(x as f32, y as f32)
            } else {
                resolve_startup_position(config.startup_position, window_size)
            }
        }
        Anchor::Default => resolve_startup_position(config.startup_position, window_size),
    }
}

fn resolve_startup_position(
    startup_position: StartupPosition,
    window_size: egui::Vec2,
) -> egui::Pos2 {
    match startup_position {
        StartupPosition::BottomLeft => {
            primary_work_area_bottom_left(window_size, POSITION_MARGIN_PX)
        }
        StartupPosition::BottomRight => {
            primary_work_area_bottom_right(window_size, POSITION_MARGIN_PX)
        }
    }
}
