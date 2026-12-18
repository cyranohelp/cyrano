use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};

/// How often [`PcmPlayer::play_to_end`] checks whether the audio has all been
/// played.
const DRAIN_INTERVAL: Duration = Duration::from_millis(20);

/// Plays mono audio, given piece by piece as it arrives, on the default output
/// device, converting it to the device's sample rate and channels. The thread
/// that creates it owns it: some systems' streams cannot move between threads.
pub struct PcmPlayer {
    queue: Arc<Mutex<PlaybackQueue>>,
    stopped: Arc<AtomicBool>,
    _stream: cpal::Stream,
}

/// The samples not yet played, at the source rate.
struct PlaybackQueue {
    samples: VecDeque<f32>,
    /// Where playback is in `samples`, in source samples.
    position: f64,
    /// Source samples per output frame.
    step: f64,
}

impl PcmPlayer {
    /// Opens the output for audio at `source_rate`. Once `stopped` is set,
    /// it plays silence.
    pub fn open(source_rate: u32, stopped: Arc<AtomicBool>) -> Result<PcmPlayer, String> {
        let device = cpal::default_host().default_output_device().ok_or("there is no audio output")?;
        let supported_config = device.default_output_config().map_err(|error| error.to_string())?;
        let config = supported_config.config();
        let queue = Arc::new(Mutex::new(PlaybackQueue {
            samples: VecDeque::new(),
            position: 0.0,
            step: f64::from(source_rate) / f64::from(config.sample_rate),
        }));
        #[expect(clippy::wildcard_enum_match_arm, reason = "cpal's formats, of which any other is unsupported")]
        let stream = match supported_config.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, &config, &queue, Arc::clone(&stopped)),
            SampleFormat::I16 => build::<i16>(&device, &config, &queue, Arc::clone(&stopped)),
            SampleFormat::U16 => build::<u16>(&device, &config, &queue, Arc::clone(&stopped)),
            SampleFormat::I32 => build::<i32>(&device, &config, &queue, Arc::clone(&stopped)),
            other_format => Err(format!("unsupported output format {other_format:?}")),
        }?;
        stream.play().map_err(|error| error.to_string())?;
        Ok(PcmPlayer { queue, stopped, _stream: stream })
    }

    pub fn append(&self, samples: &[f32]) {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner).samples.extend(samples);
    }

    /// Waits until every appended sample has been played, or playback is
    /// stopped.
    pub fn play_to_end(&self) {
        while !self.stopped.load(Ordering::Relaxed) && !self.drained() {
            thread::sleep(DRAIN_INTERVAL);
        }
    }

    /// Whether every appended sample has been played.
    fn drained(&self) -> bool {
        let queue = self.queue.lock().unwrap_or_else(PoisonError::into_inner);
        queue.position + 1.0 >= queue.samples.len() as f64
    }
}

impl PlaybackQueue {
    /// The next output sample, interpolated between the two nearest source
    /// samples; silence while waiting for more.
    fn next_sample(&mut self) -> f32 {
        let index = self.position as usize;
        let (Some(&current), Some(&next)) = (self.samples.get(index), self.samples.get(index + 1)) else {
            return 0.0;
        };
        let fraction = (self.position - index as f64) as f32;
        self.position += self.step;
        // Drops what is played, keeping the queue short.
        let played = self.position as usize;
        if played > 4096 {
            self.samples.drain(..played);
            self.position -= played as f64;
        }
        current + (next - current) * fraction
    }
}

/// A stream that writes each output sample to every channel.
fn build<T: SizedSample + FromSample<f32> + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    queue: &Arc<Mutex<PlaybackQueue>>,
    stopped: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    let channels = usize::from(config.channels);
    let queue = Arc::clone(queue);
    device
        .build_output_stream::<T, _, _>(
            *config,
            move |data: &mut [T], _info| {
                let mut queue = queue.lock().unwrap_or_else(PoisonError::into_inner);
                for frame in data.chunks_mut(channels) {
                    let sample = if stopped.load(Ordering::Relaxed) { 0.0 } else { queue.next_sample() };
                    frame.fill(T::from_sample(sample));
                }
            },
            // ALSA may report the same error at every callback, hundreds of
            // times a second: the log keeps each distinct one once per stream.
            {
                let mut logged_errors = HashSet::new();
                move |error: cpal::Error| {
                    if logged_errors.insert(error.to_string()) {
                        eprintln!("cyrano: audio output: {error} (its repeats in this stream are not logged)");
                    }
                }
            },
            None,
        )
        .map_err(|error| error.to_string())
}
