/// The sizes of a form, which the settings window and the setup wizard draw
/// apart: the wizard's window is smaller.
pub(crate) struct FormLook {
    pub(crate) label_column_width: f32,
    /// Between the label column and the fields.
    pub(crate) label_gap: f32,
    /// Between one row and the next.
    pub(crate) row_gap: f32,
    /// The key cap in the shortcut field.
    pub(crate) key_cap_height: f32,
    pub(crate) key_cap_min_width: f32,
}
