use cyrano_ai_support_session::RecordedAudio;

/// Turns recorded audio, piece by piece, into mono signed 16-bit
/// little-endian samples at the target rate. Audio at another rate is
/// resampled, linearly between its two nearest samples, across the pieces'
/// boundaries.
pub(crate) struct Pcm16Resampler {
    target_rate: u32,
    /// Recorded samples not yet passed, from the one before the next output
    /// sample on.
    pending_samples: Vec<f32>,
    /// Where the next output sample falls, in recorded samples from the first
    /// pending one.
    position: f64,
}

impl Pcm16Resampler {
    pub(crate) fn new(target_rate: u32) -> Pcm16Resampler {
        Pcm16Resampler { target_rate, pending_samples: Vec::new(), position: 0.0 }
    }

    /// The samples of `recorded_audio` at the target rate, but for those that
    /// wait for the next piece to be interpolated.
    pub(crate) fn resample(&mut self, recorded_audio: &RecordedAudio) -> Vec<u8> {
        let step = f64::from(recorded_audio.sample_rate) / f64::from(self.target_rate);
        self.pending_samples.extend_from_slice(&recorded_audio.samples);
        let mut pcm16_bytes = Vec::new();
        loop {
            let index = self.position as usize;
            let Some(&current) = self.pending_samples.get(index) else { break };
            let fraction = (self.position - index as f64) as f32;
            let sample = if fraction == 0.0 {
                current
            } else {
                let Some(&next) = self.pending_samples.get(index + 1) else { break };
                current + (next - current) * fraction
            };
            pcm16_bytes.extend_from_slice(&((sample.clamp(-1.0, 1.0) * 32_767.0).round() as i16).to_le_bytes());
            self.position += step;
        }
        let passed_samples = (self.position as usize).min(self.pending_samples.len());
        self.pending_samples.drain(..passed_samples);
        self.position -= passed_samples as f64;
        pcm16_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples(pcm16_bytes: &[u8]) -> Vec<i16> {
        pcm16_bytes.as_chunks::<2>().0.iter().map(|sample_bytes| i16::from_le_bytes(*sample_bytes)).collect()
    }

    #[test]
    fn audio_at_the_target_rate_is_only_converted() {
        // Setup SUT
        let mut pcm16_resampler = Pcm16Resampler::new(16_000);

        // Exercise
        let pcm16_bytes =
            pcm16_resampler.resample(&RecordedAudio { samples: vec![0.0, 0.5, -1.0], sample_rate: 16_000 });

        // Verify
        assert_eq!(samples(&pcm16_bytes), vec![0, 16_384, -32_767]);
    }

    #[test]
    fn audio_at_three_times_the_rate_keeps_every_third_sample() {
        // Setup SUT
        let mut pcm16_resampler = Pcm16Resampler::new(16_000);

        // Exercise
        let pcm16_bytes = pcm16_resampler
            .resample(&RecordedAudio { samples: vec![0.0, 0.1, 0.2, 0.5, 0.6, 0.7], sample_rate: 48_000 });

        // Verify
        assert_eq!(samples(&pcm16_bytes), vec![0, 16_384]);
    }

    #[test]
    fn audio_at_half_the_rate_is_interpolated_and_its_last_sample_waits_for_the_next_piece() {
        // Setup SUT
        let mut pcm16_resampler = Pcm16Resampler::new(16_000);

        // Exercise
        let pcm16_bytes = pcm16_resampler.resample(&RecordedAudio { samples: vec![0.0, 0.5], sample_rate: 8_000 });

        // Verify
        assert_eq!(samples(&pcm16_bytes), vec![0, 8_192, 16_384]);
    }

    #[test]
    fn pieces_give_the_same_samples_as_the_whole_audio() {
        // Setup SUT
        let mut pcm16_resampler = Pcm16Resampler::new(16_000);
        let recorded_samples: Vec<f32> = (0..20).map(|index| index as f32 / 20.0).collect();
        let whole_bytes = Pcm16Resampler::new(16_000)
            .resample(&RecordedAudio { samples: recorded_samples.clone(), sample_rate: 44_100 });

        // Exercise
        let piece_bytes: Vec<u8> = recorded_samples
            .chunks(7)
            .flat_map(|piece| pcm16_resampler.resample(&RecordedAudio { samples: piece.to_vec(), sample_rate: 44_100 }))
            .collect();

        // Verify
        assert_eq!(samples(&piece_bytes), samples(&whole_bytes));
    }
}
