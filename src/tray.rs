//! Notification-area icon whose menu is the overlay's only exit control.

use std::error::Error;
use std::sync::Arc;

use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Resource id `winresource` assigns to the icon embedded by `build.rs`.
const APP_ICON_RESOURCE_ID: u16 = 1;

/// The icon disappears when the returned handle is dropped.
pub(crate) fn create_tray_icon(
    ctx: egui::Context,
) -> Result<TrayIcon, Box<dyn Error + Send + Sync>> {
    let menu = Menu::new();
    menu.append(&MenuItem::new("Exit", true, None))?;

    MenuEvent::set_event_handler(Some(Arc::new(move |_event: MenuEvent| {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        ctx.request_repaint();
    })));

    let tray_icon = TrayIconBuilder::new()
        .with_tooltip("cpu-mem-overlay")
        .with_icon(Icon::from_resource(APP_ICON_RESOURCE_ID, None)?)
        .with_menu(Box::new(menu))
        .build()?;
    Ok(tray_icon)
}
