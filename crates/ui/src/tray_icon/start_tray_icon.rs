use std::sync::Arc;

use global_hotkey::hotkey::HotKey;
use tray_icon::menu::accelerator::Accelerator;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::tray_icon::tray_menu_actions::TrayMenuActions;
use crate::tray_icon::tray_menu_choice::TrayMenuChoice;
use crate::tray_icon::tray_menu_content::TrayMenuContent;
use crate::tray_icon::tray_menu_entry::TrayMenuEntry;

/// The logo alone, black on transparent, 36 pixels high: macOS tints a template
/// image to match the menu bar, and shows it 18 points high.
#[cfg(target_os = "macos")]
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-tray-template-36.png");
#[cfg(target_os = "macos")]
const TRAY_ICON_SCALE_FACTOR: f64 = 2.0;
/// The app icon, in its colours, which Windows scales to the notification
/// area's size at the display's scale.
#[cfg(target_os = "windows")]
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-icon-64.png");
#[cfg(target_os = "windows")]
const TRAY_ICON_SCALE_FACTOR: f64 = 1.0;

/// Puts the desktop app's icon in the macOS menu bar, or in Windows's
/// notification area. A click on it opens
/// its menu, as `tray_menu_content` says; choosing an item does what
/// `tray_menu_actions` say. The
/// icon stays until the returned value is dropped. On macOS it must be called
/// on the main thread, once the event loop runs; on Windows on a thread that
/// runs a message loop.
pub(crate) fn start_tray_icon(
    tray_menu_actions: TrayMenuActions,
    tray_menu_content: &TrayMenuContent,
) -> Result<TrayIcon, String> {
    let menu = tray_menu(tray_menu_content)?;
    MenuEvent::set_event_handler(Some(Arc::new(move |menu_event: MenuEvent| {
        if let Some(tray_menu_choice) = TrayMenuChoice::of_item_id(menu_event.id().as_ref()) {
            tray_menu_actions.choose(tray_menu_choice);
        }
    })));
    // The PNG is embedded at build time, and the tests decode it.
    let icon_data = eframe::icon_data::from_png_bytes(TRAY_ICON_PNG).expect("the embedded tray icon is a valid PNG");
    let icon = Icon::from_rgba_with_scale(icon_data.rgba, icon_data.width, icon_data.height, TRAY_ICON_SCALE_FACTOR)
        .map_err(|error| format!("the tray icon: {error}"))?;
    let tray_icon_builder = TrayIconBuilder::new().with_menu(Box::new(menu)).with_menu_on_left_click(true);
    #[cfg(target_os = "macos")]
    let tray_icon_builder = tray_icon_builder.with_icon_templated(icon);
    #[cfg(target_os = "windows")]
    let tray_icon_builder = tray_icon_builder.with_icon(icon);
    tray_icon_builder
        .with_tooltip(tray_menu_content.user_interface_text.tray_icon_tooltip)
        .build()
        .map_err(|error| format!("the tray icon: {error}"))
}

/// Shows `tray_menu_content` in the tray icon's menu and tooltip, in place
/// of the ones it showed: the icon stays.
pub(crate) fn change_tray_menu(tray_icon: &TrayIcon, tray_menu_content: &TrayMenuContent) -> Result<(), String> {
    let menu = tray_menu(tray_menu_content)?;
    tray_icon.set_menu(Some(Box::new(menu)));
    tray_icon
        .set_tooltip(Some(tray_menu_content.user_interface_text.tray_icon_tooltip))
        .map_err(|error| format!("the tray icon: {error}"))
}

/// The tray icon's menu of `tray_menu_content`. Its items keep their IDs,
/// which the menu's event handler acts on, whatever their text.
fn tray_menu(tray_menu_content: &TrayMenuContent) -> Result<Menu, String> {
    let menu = Menu::new();
    let menu_error = |error| format!("the tray menu: {error}");
    for tray_menu_entry in tray_menu_content.entries() {
        match tray_menu_entry {
            TrayMenuEntry::Item { tray_menu_choice, text, shortcut } => {
                let accelerator = shortcut.map(|shortcut: HotKey| Accelerator::new(shortcut.mods, shortcut.key));
                menu.append(&MenuItem::with_id(tray_menu_choice.item_id(), text, true, accelerator))
                    .map_err(menu_error)?;
            }
            TrayMenuEntry::Separator => menu.append(&PredefinedMenuItem::separator()).map_err(menu_error)?,
        }
    }
    Ok(menu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tray_icon_decodes_to_an_image_with_transparent_pixels() {
        // Exercise
        let icon_data = eframe::icon_data::from_png_bytes(TRAY_ICON_PNG).unwrap();

        // Verify
        assert!(icon_data.rgba.chunks(4).any(|pixel| pixel[3] == 0));
    }
}
