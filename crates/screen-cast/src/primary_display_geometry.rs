/// Where the primary display is in the compositor's logical layout, in which
/// the screen cast portal places the monitor that it shares, and its size in
/// its own pixels, with its scale. On GNOME, Mutter's display configuration
/// says them, for the display that XWayland's RandR makes primary: the
/// entrypoint reads them, so that the screen capturer checks that it casts
/// the primary display, and none other that the user chose or that a restore
/// token restored.
#[derive(Clone, Debug, PartialEq)]
pub struct PrimaryDisplayGeometry {
    /// Its top-left corner in the logical layout.
    pub logical_x: i32,
    pub logical_y: i32,
    /// Its size in its own pixels, which its screenshot has.
    pub pixel_width: u32,
    pub pixel_height: u32,
    /// Its pixels per logical pixel, the screenshot's scale factor.
    pub scale: f64,
}
