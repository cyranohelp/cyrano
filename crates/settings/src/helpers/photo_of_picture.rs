use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};

/// The largest side of a helper's photo: the desktop app draws a portrait at
/// most 64 points wide, 128 pixels on a display of double density.
pub(crate) const LARGEST_HELPER_PHOTO_SIDE: u32 = 128;
/// The largest side of the user's photo, which the support app draws too, at
/// most 96 pixels wide: 192 on a display of double density. A phone of triple
/// density would take 288, but no photo that large fits in the 8 KiB of an
/// `open` at the qualities tried, and few of 192 do.
pub(crate) const LARGEST_USER_PHOTO_SIDE: u32 = 192;
/// The sides tried, largest first, from the photo's largest side down: the
/// smallest fit the user's own photo, which travels to the helpers.
const SIDES: [u32; 5] = [192, 160, 128, 96, 64];
/// The JPEG qualities tried for each side, best first.
const QUALITIES: [u8; 4] = [80, 70, 60, 50];

/// A photo of the picture that the user picked, a JPEG or a PNG: a square
/// cut of it, as the portraits show it (centred across, a quarter of the way
/// down), made a JPEG of at most `largest_side` pixels square and
/// `maximum_length` bytes that the helpers file keeps, as large and as good
/// as fits. The picture comes from any file the user picked.
pub(crate) fn photo_of_picture(picture: &[u8], largest_side: u32, maximum_length: usize) -> Result<Vec<u8>, String> {
    let decoded_picture = upright_picture(picture).map_err(|error| error.to_string())?;
    let (left, top, side) = square_cut(decoded_picture.width(), decoded_picture.height());
    if side == 0 {
        return Err("the picture is empty".to_string());
    }
    let square_picture = decoded_picture.crop_imm(left, top, side, side);
    for photo_side in SIDES.into_iter().filter(|photo_side| *photo_side <= largest_side) {
        let resized_picture = square_picture.resize_exact(photo_side, photo_side, FilterType::Lanczos3);
        // JPEG has no transparency: a transparent PNG's pixels keep their
        // colours.
        let rgb_picture = resized_picture.to_rgb8();
        for quality in QUALITIES {
            let photo = jpeg_of(&rgb_picture, quality)?;
            if photo.len() <= maximum_length {
                return Ok(photo);
            }
        }
    }
    Err(format!("the picture does not fit in {maximum_length} bytes"))
}

/// The picture decoded, and turned as its EXIF orientation says: a phone
/// keeps its photos as the camera took them, and only that tag turns them
/// upright.
fn upright_picture(picture: &[u8]) -> Result<DynamicImage, Box<dyn std::error::Error>> {
    let mut picture_decoder = ImageReader::new(Cursor::new(picture)).with_guessed_format()?.into_decoder()?;
    let orientation = picture_decoder.orientation()?;
    let mut decoded_picture = DynamicImage::from_decoder(picture_decoder)?;
    decoded_picture.apply_orientation(orientation);
    Ok(decoded_picture)
}

/// The left, the top and the side of the square that a picture of `width`
/// by `height` gives: centred across, and a quarter of the way down.
fn square_cut(width: u32, height: u32) -> (u32, u32, u32) {
    let side = width.min(height);
    ((width - side) / 2, (height - side) / 4, side)
}

fn jpeg_of(rgb_picture: &RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut photo = Vec::new();
    JpegEncoder::new_with_quality(&mut photo, quality).encode_image(rgb_picture).map_err(|error| error.to_string())?;
    Ok(photo)
}

#[cfg(test)]
mod tests {
    use image::{ImageFormat, Rgb, Rgba, RgbaImage};

    use cyrano_configuration::HelpersFile;

    use super::*;

    /// `picture` encoded as a PNG.
    fn png_of(picture: &RgbaImage) -> Vec<u8> {
        let mut png = Vec::new();
        picture.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).unwrap();
        png
    }

    /// `picture` encoded as a JPEG with an EXIF segment that holds only the
    /// orientation tag, of value `orientation`, as a phone's camera writes it.
    fn jpeg_with_orientation(picture: &RgbImage, orientation: u8) -> Vec<u8> {
        let jpeg = jpeg_of(picture, 90).unwrap();
        let mut exif_segment = vec![0xFF, 0xE1, 0x00, 0x22];
        exif_segment.extend_from_slice(b"Exif\0\0");
        // A big-endian TIFF header, then one IFD of one entry: the
        // orientation (0x0112), one SHORT, and no next IFD.
        exif_segment.extend_from_slice(&[b'M', b'M', 0x00, 0x2A, 0x00, 0x00, 0x00, 0x08, 0x00, 0x01]);
        exif_segment.extend_from_slice(&[
            0x01,
            0x12,
            0x00,
            0x03,
            0x00,
            0x00,
            0x00,
            0x01,
            0x00,
            orientation,
            0x00,
            0x00,
        ]);
        exif_segment.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
        // Right after the JPEG's start of image.
        [&jpeg[..2], &exif_segment[..], &jpeg[2..]].concat()
    }

    #[test]
    fn a_wide_picture_is_cut_in_the_middle() {
        // Exercise and verify
        assert_eq!(square_cut(300, 100), (100, 0, 100));
    }

    #[test]
    fn a_tall_picture_is_cut_a_quarter_of_the_way_down() {
        // Exercise and verify
        assert_eq!(square_cut(100, 500), (0, 100, 100));
    }

    #[test]
    fn a_png_becomes_a_square_jpeg() {
        // Setup SUT
        let picture = RgbaImage::from_pixel(400, 300, Rgba([200, 120, 40, 255]));

        // Exercise
        let photo =
            photo_of_picture(&png_of(&picture), LARGEST_HELPER_PHOTO_SIDE, HelpersFile::MAXIMUM_PHOTO_LENGTH).unwrap();

        // Verify
        let decoded_photo = image::load_from_memory_with_format(&photo, ImageFormat::Jpeg).unwrap();
        assert_eq!(decoded_photo.width(), decoded_photo.height());
    }

    #[test]
    fn a_large_picture_becomes_a_photo_of_the_largest_side_asked() {
        // Setup SUT
        let picture = RgbaImage::from_pixel(1200, 1600, Rgba([200, 120, 40, 255]));

        // Exercise
        let photo =
            photo_of_picture(&png_of(&picture), LARGEST_HELPER_PHOTO_SIDE, HelpersFile::MAXIMUM_PHOTO_LENGTH).unwrap();

        // Verify
        let decoded_photo = image::load_from_memory_with_format(&photo, ImageFormat::Jpeg).unwrap();
        assert_eq!(decoded_photo.width(), LARGEST_HELPER_PHOTO_SIDE);
    }

    #[test]
    fn a_detailed_picture_fits_in_the_helpers_files_limit() {
        // Setup SUT
        let picture = RgbaImage::from_fn(1200, 1600, |x, y| {
            let noise = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).wrapping_mul(97);
            Rgba([noise as u8, (noise >> 8) as u8, (noise >> 16) as u8, 255])
        });

        // Exercise
        let photo =
            photo_of_picture(&png_of(&picture), LARGEST_HELPER_PHOTO_SIDE, HelpersFile::MAXIMUM_PHOTO_LENGTH).unwrap();

        // Verify
        assert!(photo.len() <= HelpersFile::MAXIMUM_PHOTO_LENGTH, "{} bytes", photo.len());
    }

    #[test]
    fn a_detailed_picture_fits_in_the_limit_of_the_users_photo() {
        // Setup SUT
        let picture = RgbaImage::from_fn(1200, 1600, |x, y| {
            let noise = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).wrapping_mul(97);
            Rgba([noise as u8, (noise >> 8) as u8, (noise >> 16) as u8, 255])
        });

        // Exercise
        let photo =
            photo_of_picture(&png_of(&picture), LARGEST_USER_PHOTO_SIDE, HelpersFile::MAXIMUM_USER_PHOTO_LENGTH)
                .unwrap();

        // Verify
        assert!(photo.len() <= HelpersFile::MAXIMUM_USER_PHOTO_LENGTH, "{} bytes", photo.len());
    }

    #[test]
    fn a_phone_photo_taken_sideways_is_turned_upright() {
        // Setup SUT
        // Kept tall, black above and white below, with an orientation that
        // turns it a quarter clockwise: upright, it is wide, white on the
        // left and black on the right.
        let picture = RgbImage::from_fn(100, 200, |_, y| if y < 100 { Rgb([0, 0, 0]) } else { Rgb([255, 255, 255]) });
        let phone_photo = jpeg_with_orientation(&picture, 6);

        // Exercise
        let photo =
            photo_of_picture(&phone_photo, LARGEST_HELPER_PHOTO_SIDE, HelpersFile::MAXIMUM_PHOTO_LENGTH).unwrap();

        // Verify
        let decoded_photo = image::load_from_memory_with_format(&photo, ImageFormat::Jpeg).unwrap().to_luma8();
        let side = decoded_photo.width();
        assert_eq!(
            (
                decoded_photo.get_pixel(side / 8, side / 2).0[0] > 128,
                decoded_photo.get_pixel(side * 7 / 8, side / 2).0[0] > 128
            ),
            (true, false)
        );
    }

    #[test]
    fn a_file_that_is_not_a_picture_is_an_error() {
        // Exercise and verify
        assert!(photo_of_picture(b"%PDF-1.7", LARGEST_HELPER_PHOTO_SIDE, HelpersFile::MAXIMUM_PHOTO_LENGTH).is_err());
    }
}
