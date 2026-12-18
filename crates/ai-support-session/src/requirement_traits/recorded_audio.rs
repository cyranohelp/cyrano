/// Mono audio, with samples from -1 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedAudio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}
