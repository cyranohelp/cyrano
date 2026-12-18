use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, StreamConfig};
use cyrano_ai_support_session::{Microphone, Recording, RequirementError};

use crate::cpal_recording::CpalRecording;

/// How long the system may take to open the microphone.
const OPENING_TIMEOUT: Duration = Duration::from_secs(5);

/// Records the system's default input device. On macOS the first recording
/// asks for the Microphone permission.
#[derive(Default)]
pub struct CpalMicrophone;

impl CpalMicrophone {
    pub fn new() -> Self {
        CpalMicrophone
    }
}

impl Microphone for CpalMicrophone {
    fn start_recording(&self) -> Result<Box<dyn Recording>, RequirementError> {
        let samples = Arc::new(Mutex::new(Vec::new()));
        let (opened_sender, opened_receiver) = mpsc::channel();
        let (stop_sender, stop_receiver) = mpsc::channel();
        let recorded_samples = Arc::clone(&samples);
        // Some systems' streams cannot move between threads: one thread owns it.
        let recording_thread = thread::spawn(move || record(&recorded_samples, &opened_sender, &stop_receiver));
        let sample_rate = opened_receiver
            .recv_timeout(OPENING_TIMEOUT)
            .map_err(|_| RequirementError::new("the microphone did not open"))??;
        Ok(Box::new(CpalRecording::new(samples, sample_rate, stop_sender, recording_thread)))
    }
}

/// Opens the default input, reports its sample rate, and records into
/// `samples` until told to stop.
fn record(
    samples: &Arc<Mutex<Vec<f32>>>,
    opened_sender: &Sender<Result<u32, RequirementError>>,
    stop_receiver: &Receiver<()>,
) {
    let stream = match open_stream(samples) {
        Ok((stream, sample_rate)) => {
            let _ = opened_sender.send(Ok(sample_rate));
            stream
        }
        Err(error) => {
            let _ = opened_sender.send(Err(error));
            return;
        }
    };
    // Waits for the stop, or for the recording to be dropped.
    let _ = stop_receiver.recv();
    drop(stream);
}

fn open_stream(samples: &Arc<Mutex<Vec<f32>>>) -> Result<(cpal::Stream, u32), RequirementError> {
    let device =
        cpal::default_host().default_input_device().ok_or_else(|| RequirementError::new("there is no microphone"))?;
    let supported_config = device.default_input_config().map_err(describe)?;
    let config = supported_config.config();
    #[expect(clippy::wildcard_enum_match_arm, reason = "cpal's formats, of which any other is unsupported")]
    let stream = match supported_config.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, &config, samples, |sample| sample),
        SampleFormat::I16 => build::<i16>(&device, &config, samples, |sample| f32::from(sample) / 32_768.0),
        SampleFormat::U16 => {
            build::<u16>(&device, &config, samples, |sample| (f32::from(sample) - 32_768.0) / 32_768.0)
        }
        SampleFormat::I32 => build::<i32>(&device, &config, samples, |sample| sample as f32 / 2_147_483_648.0),
        other_format => Err(RequirementError::new(format!("unsupported microphone format {other_format:?}"))),
    }?;
    stream.play().map_err(describe)?;
    Ok((stream, config.sample_rate))
}

/// A stream that averages each frame's channels into one mono sample.
fn build<T: SizedSample + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    samples: &Arc<Mutex<Vec<f32>>>,
    to_f32: fn(T) -> f32,
) -> Result<cpal::Stream, RequirementError> {
    let channels = usize::from(config.channels);
    let samples = Arc::clone(samples);
    device
        .build_input_stream::<T, _, _>(
            *config,
            move |data: &[T], _info| {
                let mut samples = samples.lock().unwrap_or_else(PoisonError::into_inner);
                samples.extend(
                    data.chunks(channels)
                        .map(|frame| frame.iter().map(|&sample| to_f32(sample)).sum::<f32>() / frame.len() as f32),
                );
            },
            // ALSA may report the same error at every callback, hundreds of
            // times a second: the log keeps each distinct one once per stream.
            {
                let mut logged_errors = HashSet::new();
                move |error: cpal::Error| {
                    if logged_errors.insert(error.to_string()) {
                        eprintln!("cyrano: microphone: {error} (its repeats in this stream are not logged)");
                    }
                }
            },
            None,
        )
        .map_err(describe)
}

fn describe(error: impl std::fmt::Display) -> RequirementError {
    RequirementError::new(format!("microphone: {error}"))
}
