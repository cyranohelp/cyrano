/// The messages of a pairing that its keys bind, as each side sent or
/// received them: CPace's session identifier and shares, and ML-KEM's
/// encapsulation key and ciphertext. A message changed on the way gives the
/// two sides different transcripts, so different keys, and the pairing fails.
pub(crate) struct PairingTranscript<'a> {
    pub(crate) session_id: &'a [u8; 16],
    pub(crate) desktop_app_share: &'a [u8; 32],
    pub(crate) support_app_share: &'a [u8; 32],
    pub(crate) encapsulation_key: &'a [u8],
    pub(crate) ciphertext: &'a [u8],
}
