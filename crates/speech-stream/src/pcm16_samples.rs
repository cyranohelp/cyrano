use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// The samples, from -1 to 1, of a piece of an AI provider's audio: mono signed
/// 16-bit little-endian PCM in base64. The audio is an untrusted boundary:
/// it is decoded here, once.
pub fn pcm16_samples(audio_base64: &str) -> Result<Vec<f32>, String> {
    let pcm16_bytes = STANDARD.decode(audio_base64).map_err(|error| format!("the speech's audio: {error}"))?;
    Ok(pcm16_bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|sample_bytes| f32::from(i16::from_le_bytes(*sample_bytes)) / 32_768.0)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn little_endian_samples_are_scaled_to_floats() {
        // Exercise
        let samples = pcm16_samples(&STANDARD.encode([0x00, 0x40, 0x00, 0xC0]));

        // Verify
        assert_eq!(samples, Ok(vec![0.5, -0.5]));
    }

    #[test]
    fn audio_that_is_not_base64_is_an_error() {
        // Exercise and verify
        assert!(pcm16_samples("not base64!").is_err());
    }
}
