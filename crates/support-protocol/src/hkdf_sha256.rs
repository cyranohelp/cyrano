use hkdf::Hkdf;
use sha2::Sha256;

/// HKDF-SHA256 with no salt, into `N` bytes.
pub(crate) fn hkdf_sha256<const N: usize>(input_key_material: &[u8], info: &[u8]) -> [u8; N] {
    let mut key = [0; N];
    // Every caller asks for at most 64 bytes, far below HKDF-SHA256's limit
    // of 255 hashes.
    Hkdf::<Sha256>::new(None, input_key_material).expand(info, &mut key).expect("an HKDF output of at most 64 bytes");
    key
}
