use global_hotkey::hotkey::{HotKey, Modifiers};
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip, Tray};

use crate::keysym_of_code::keysym_of_code;
use crate::tray_icon::tray_menu_actions::TrayMenuActions;
use crate::tray_icon::tray_menu_content::TrayMenuContent;
use crate::tray_icon::tray_menu_entry::TrayMenuEntry;

/// The tray icon as a pixmap: the logo alone, in the app icon's yellow on
/// transparent, as wide as its square, for the hosts that show the pixmap.
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../../../assets/icons/cyrano-tray-64.png");

/// The StatusNotifierItem's ID: the desktop app's own name.
const ITEM_ID: &str = "cyrano";

/// The tray icon's name in the icon theme, where the `.deb` installs it: a
/// symbolic icon, the logo alone, which the notification area draws in the
/// colour of its panel's text, light on a dark panel and dark on a light one.
/// It does so only for a name that ends in `-symbolic`. Some hosts of a
/// StatusNotifierItem, such as Ayatana's indicator service on Xubuntu, show
/// only the theme's icon of that name, and the theme's missing image for
/// none: the tray sends both the name and the pixmap, which shows where the
/// theme lacks the icon, as in a build run from the repository.
const TRAY_ICON_NAME: &str = "cyrano-tray-symbolic";

/// The modifiers as the menu's items show them, as the configuration writes
/// them.
const MODIFIER_NAMES: [(Modifiers, &str); 4] =
    [(Modifiers::CONTROL, "Ctrl"), (Modifiers::ALT, "Alt"), (Modifiers::SHIFT, "Shift"), (Modifiers::META, "Super")];

/// The desktop app's tray icon on Linux: a StatusNotifierItem, which ksni
/// serves on the session bus, and which the notification area shows with its
/// menu.
pub(crate) struct StatusNotifierTray {
    pub(crate) tray_menu_actions: TrayMenuActions,
    pub(crate) tray_menu_content: TrayMenuContent,
    icon_pixmap: Icon,
}

impl StatusNotifierTray {
    pub(crate) fn new(tray_menu_actions: TrayMenuActions, tray_menu_content: TrayMenuContent) -> StatusNotifierTray {
        // The PNG is embedded at build time, and the tests decode it.
        let icon_data =
            eframe::icon_data::from_png_bytes(TRAY_ICON_PNG).expect("the embedded tray icon is a valid PNG");
        StatusNotifierTray { tray_menu_actions, tray_menu_content, icon_pixmap: argb_icon(&icon_data) }
    }
}

impl Tray for StatusNotifierTray {
    /// A click on the icon opens the menu, as on macOS.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        ITEM_ID.to_string()
    }

    fn title(&self) -> String {
        self.tray_menu_content.user_interface_text.tray_icon_title.to_string()
    }

    fn icon_name(&self) -> String {
        TRAY_ICON_NAME.to_string()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![self.icon_pixmap.clone()]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.tray_menu_content.user_interface_text.tray_icon_tooltip.to_string(),
            ..ToolTip::default()
        }
    }

    /// The menu's items each do what the tray menu actions say: ksni calls
    /// them on its own thread, and they only send, so it never waits.
    fn menu(&self) -> Vec<MenuItem<StatusNotifierTray>> {
        self.tray_menu_content
            .entries()
            .into_iter()
            .map(|tray_menu_entry| match tray_menu_entry {
                TrayMenuEntry::Item { tray_menu_choice, text, shortcut } => StandardItem {
                    label: item_label(&text, shortcut),
                    activate: Box::new(move |status_notifier_tray: &mut StatusNotifierTray| {
                        status_notifier_tray.tray_menu_actions.choose(tray_menu_choice);
                    }),
                    ..StandardItem::default()
                }
                .into(),
                TrayMenuEntry::Separator => MenuItem::Separator,
            })
            .collect()
    }
}

/// The label of the item of `text` and `shortcut`: the text, then the
/// shortcut in brackets. dbusmenu has a property for an item's shortcut, but
/// the notification area draws it only where its host gives the menu an
/// accelerator group, which Ayatana's indicator service on Xubuntu does not.
/// A label's underscore marks the access key that follows, and two show one.
fn item_label(text: &str, shortcut: Option<HotKey>) -> String {
    let escaped_text = text.replace('_', "__");
    match shortcut.and_then(shortcut_text) {
        Some(shortcut_text) => format!("{escaped_text} ({shortcut_text})"),
        None => escaped_text,
    }
}

/// `hot_key` as a menu item shows it: its modifiers, then its key by the name
/// of its X keysym, a letter in upper case. None for a key that has no name.
fn shortcut_text(hot_key: HotKey) -> Option<String> {
    let keysym = keysym_of_code(hot_key.key)?;
    let key_name = if keysym.chars().count() == 1 { keysym.to_uppercase() } else { keysym };
    let modifier_names =
        MODIFIER_NAMES.iter().filter(|(modifier, _)| hot_key.mods.contains(*modifier)).map(|(_, name)| *name);
    Some(modifier_names.chain(std::iter::once(key_name.as_str())).collect::<Vec<_>>().join("+"))
}

/// The ARGB32 pixmap, in network byte order, of the RGBA `icon_data`.
fn argb_icon(icon_data: &eframe::egui::IconData) -> Icon {
    let data = icon_data
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[red, green, blue, alpha]| [alpha, red, green, blue])
        .collect();
    Icon {
        width: i32::try_from(icon_data.width).expect("the tray icon is 64 pixels wide"),
        height: i32::try_from(icon_data.height).expect("the tray icon is 64 pixels high"),
        data,
    }
}

#[cfg(test)]
mod tests {
    use global_hotkey::hotkey::Code;

    use super::*;

    #[test]
    fn a_pixel_of_the_pixmap_puts_its_alpha_first() {
        // Exercise
        let icon = argb_icon(&eframe::egui::IconData { rgba: vec![10, 20, 30, 40], width: 1, height: 1 });

        // Verify
        assert_eq!(icon.data, vec![40, 10, 20, 30]);
    }

    #[test]
    fn an_item_with_a_shortcut_shows_it_in_brackets_after_its_text() {
        // Exercise
        let label =
            item_label("Ask for help", Some(HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyH)));

        // Verify
        assert_eq!(label, "Ask for help (Ctrl+Alt+H)");
    }

    #[test]
    fn super_with_a_function_key_shows_as_super() {
        // Exercise
        let label = item_label("Ask for help", Some(HotKey::new(Some(Modifiers::META | Modifiers::SHIFT), Code::F12)));

        // Verify
        assert_eq!(label, "Ask for help (Shift+Super+F12)");
    }

    #[test]
    fn an_item_with_a_shortcut_on_a_key_without_a_keysym_shows_its_text_alone() {
        // Exercise
        let label = item_label("Ask for help", Some(HotKey::new(None, Code::AudioVolumeUp)));

        // Verify
        assert_eq!(label, "Ask for help");
    }

    #[test]
    fn an_item_without_a_shortcut_shows_its_text_alone() {
        // Exercise
        let label = item_label("Settings", None);

        // Verify
        assert_eq!(label, "Settings");
    }

    #[test]
    fn an_underscore_in_an_items_text_shows_as_one() {
        // Exercise
        let label = item_label("Ask_for help", None);

        // Verify
        assert_eq!(label, "Ask__for help");
    }

    #[test]
    fn the_tray_icon_decodes_to_an_image_with_transparent_pixels() {
        // Exercise
        let icon_data = eframe::icon_data::from_png_bytes(TRAY_ICON_PNG).unwrap();

        // Verify
        assert!(icon_data.rgba.chunks(4).any(|pixel| pixel[3] == 0));
    }
}
