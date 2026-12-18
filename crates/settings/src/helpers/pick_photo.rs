use crate::helpers::photo_of_picture::photo_of_picture;

/// The extensions of the pictures that the file dialog offers, in both
/// cases: GTK's filters tell them apart.
const PICTURE_EXTENSIONS: [&str; 6] = ["jpg", "jpeg", "png", "JPG", "JPEG", "PNG"];

/// Opens the system's file dialog on the pictures, under the filter named
/// `pictures`, and makes a photo of at most `largest_side` pixels square and
/// `maximum_length` bytes of the one the user picks: `None` when they pick
/// none. It blocks until the dialog closes, as a modal dialog does.
pub(crate) fn pick_photo(pictures: &str, largest_side: u32, maximum_length: usize) -> Option<Result<Vec<u8>, String>> {
    let path = rfd::FileDialog::new().add_filter(pictures, &PICTURE_EXTENSIONS).pick_file()?;
    Some(
        std::fs::read(&path)
            .map_err(|error| format!("{}: {error}", path.display()))
            .and_then(|picture| photo_of_picture(&picture, largest_side, maximum_length)),
    )
}
