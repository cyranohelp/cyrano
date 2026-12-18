/// The trigger that the desktop bound the shortcut to, under Wayland, as the
/// desktop app that opened the settings window last heard of it, GNOME's own
/// description of it, which the window shows as it is. The configured
/// shortcut was only proposed to the desktop, and the user may have chosen
/// another in its dialog or changed it in its settings since: the window
/// shows this in its place, and offers no change of it. It is `None` where
/// the desktop bound nothing, and always on X11 and macOS.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoundTriggers {
    pub shortcut: Option<String>,
}
