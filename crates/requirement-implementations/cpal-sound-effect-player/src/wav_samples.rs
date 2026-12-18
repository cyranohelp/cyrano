/// The sample rate of the sound effects' files.
pub(crate) const SAMPLE_RATE: u32 = 48_000;

/// The length of a WAV file's canonical header: `RIFF`, the 16-byte `fmt `
/// chunk, then the `data` chunk's header.
const CANONICAL_HEADER_LENGTH: usize = 44;

/// The samples, from -1 to 1, of `wav`: a file as `make_sound_effects.py`
/// writes it, the canonical 44-byte header, which is skipped, then mono
/// signed 16-bit little-endian PCM at [`SAMPLE_RATE`]. The files are the
/// desktop app's own, embedded in it, so they are not checked here: a test
/// checks each one's header.
pub(crate) fn wav_samples(wav: &[u8]) -> Vec<f32> {
    wav[CANONICAL_HEADER_LENGTH..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|sample_bytes| f32::from(i16::from_le_bytes(*sample_bytes)) / 32_768.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn little_endian_samples_after_the_header_are_scaled_to_floats() {
        // Setup SUT
        let mut wav = vec![0; CANONICAL_HEADER_LENGTH];
        wav.extend([0x00, 0x40, 0x00, 0xC0]);

        // Exercise
        let samples = wav_samples(&wav);

        // Verify
        assert_eq!(samples, vec![0.5, -0.5]);
    }
}
