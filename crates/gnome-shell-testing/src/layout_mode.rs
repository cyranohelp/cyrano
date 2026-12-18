/// How the monitors' positions and sizes are measured: Mutter's
/// `MetaLogicalMonitorLayoutMode`.
#[derive(Clone, Copy, Debug)]
pub enum LayoutMode {
    /// In logical pixels, each monitor's framebuffer scaled: GNOME's own,
    /// which fractional scales need.
    Logical = 1,
    /// In physical pixels, which `gdctl` can still choose.
    Physical = 2,
}
