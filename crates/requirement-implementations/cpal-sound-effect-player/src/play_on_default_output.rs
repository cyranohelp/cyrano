use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};

use crate::wav_samples::SAMPLE_RATE;

/// How often the playing thread checks whether every sample has been played.
const DRAIN_INTERVAL: Duration = Duration::from_millis(20);
/// How long, beyond the samples' own duration, the playing thread waits for
/// an output that stops asking for samples, before it gives up on it.
const DRAIN_TIMEOUT: Duration = Duration::from_secs(2);

/// Where the output is in the samples that it plays.
struct Playback {
    samples: Arc<[f32]>,
    /// In samples, at [`SAMPLE_RATE`].
    position: f64,
    /// Samples per output frame.
    step: f64,
}

/// Plays the mono `samples`, at [`SAMPLE_RATE`], on the default output
/// device, converting them to its sample rate and channels, and returns once
/// they have all been played. It blocks, on a thread of its own: some
/// systems' streams cannot move between threads.
pub(crate) fn play_on_default_output(samples: Arc<[f32]>) -> Result<(), String> {
    let device = cpal::default_host().default_output_device().ok_or("there is no audio output")?;
    let supported_config = device.default_output_config().map_err(|error| error.to_string())?;
    let config = supported_config.config();
    let samples_duration = Duration::from_secs_f64(samples.len() as f64 / f64::from(SAMPLE_RATE));
    let playback = Arc::new(Mutex::new(Playback {
        samples,
        position: 0.0,
        step: f64::from(SAMPLE_RATE) / f64::from(config.sample_rate),
    }));
    #[expect(clippy::wildcard_enum_match_arm, reason = "cpal's formats, of which any other is unsupported")]
    let stream = match supported_config.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, &playback),
        SampleFormat::I16 => build::<i16>(&device, &config, &playback),
        SampleFormat::U16 => build::<u16>(&device, &config, &playback),
        SampleFormat::I32 => build::<i32>(&device, &config, &playback),
        other_format => Err(format!("unsupported output format {other_format:?}")),
    }?;
    stream.play().map_err(|error| error.to_string())?;
    let deadline = Instant::now() + samples_duration + DRAIN_TIMEOUT;
    while !playback.lock().unwrap_or_else(PoisonError::into_inner).played() && Instant::now() < deadline {
        thread::sleep(DRAIN_INTERVAL);
    }
    Ok(())
}

impl Playback {
    /// The next output sample, interpolated between the two nearest
    /// samples; silence once they have all been played.
    fn next_sample(&mut self) -> f32 {
        let index = self.position as usize;
        let (Some(&current), Some(&next)) = (self.samples.get(index), self.samples.get(index + 1)) else {
            return 0.0;
        };
        let fraction = (self.position - index as f64) as f32;
        self.position += self.step;
        current + (next - current) * fraction
    }

    fn played(&self) -> bool {
        self.position + 1.0 >= self.samples.len() as f64
    }
}

/// A stream that writes each output sample to every channel.
fn build<T: SizedSample + FromSample<f32> + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    playback: &Arc<Mutex<Playback>>,
) -> Result<cpal::Stream, String> {
    let channels = usize::from(config.channels);
    let playback = Arc::clone(playback);
    device
        .build_output_stream::<T, _, _>(
            *config,
            move |data: &mut [T], _info| {
                let mut playback = playback.lock().unwrap_or_else(PoisonError::into_inner);
                for frame in data.chunks_mut(channels) {
                    frame.fill(T::from_sample(playback.next_sample()));
                }
            },
            // ALSA may report the same error at every callback, hundreds of
            // times a second: the log keeps each distinct one once per stream.
            {
                let mut logged_errors = HashSet::new();
                move |error: cpal::Error| {
                    if logged_errors.insert(error.to_string()) {
                        eprintln!("cyrano: sound effects' output: {error} (its repeats in this stream are not logged)");
                    }
                }
            },
            None,
        )
        .map_err(|error| error.to_string())
}
