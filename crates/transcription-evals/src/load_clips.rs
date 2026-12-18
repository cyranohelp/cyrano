use std::path::Path;

use cyrano_ai_support_session::Language;
use serde::Deserialize;

use crate::clip::Clip;
use crate::language_name::language_name;

/// A clip as `clips/clips.json` lists it: its audio is `<name>.flac` beside it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipEntry {
    name: String,
    language: String,
    text: String,
}

/// The clips of `clips_directory`, with their audio, or only those whose name
/// contains `clip_filter`.
pub(crate) fn load_clips(clips_directory: &Path, clip_filter: Option<&str>) -> Result<Vec<Clip>, String> {
    read_clip_entries(clips_directory)?
        .into_iter()
        .filter(|clip_entry| clip_filter.is_none_or(|clip_filter| clip_entry.name.contains(clip_filter)))
        .map(|clip_entry| {
            let language = clip_language(&clip_entry.language)?;
            let (samples, sample_rate) = decode_flac(&clips_directory.join(format!("{}.flac", clip_entry.name)))?;
            Ok(Clip { name: clip_entry.name, language, expected_text: clip_entry.text, samples, sample_rate })
        })
        .collect()
}

fn read_clip_entries(clips_directory: &Path) -> Result<Vec<ClipEntry>, String> {
    let clips_path = clips_directory.join("clips.json");
    let clips_json =
        std::fs::read_to_string(&clips_path).map_err(|error| format!("{}: {error}", clips_path.display()))?;
    serde_json::from_str(&clips_json).map_err(|error| format!("{}: {error}", clips_path.display()))
}

fn clip_language(name: &str) -> Result<Language, String> {
    Language::ALL
        .into_iter()
        .find(|language| language_name(*language) == name)
        .ok_or_else(|| format!("no language of the desktop app is named {name}"))
}

/// The samples of a mono FLAC file, in [-1, 1], and their rate.
fn decode_flac(flac_path: &Path) -> Result<(Vec<f32>, u32), String> {
    let describe = |error: claxon::Error| format!("{}: {error}", flac_path.display());
    let mut flac_reader = claxon::FlacReader::open(flac_path).map_err(describe)?;
    let stream_info = flac_reader.streaminfo();
    // The speech recognizers take one channel, which make-clips.sh writes.
    if stream_info.channels != 1 {
        return Err(format!("{} has {} channels, not one", flac_path.display(), stream_info.channels));
    }
    let full_scale = (1_i64 << (stream_info.bits_per_sample - 1)) as f32;
    let samples = flac_reader
        .samples()
        .map(|sample| sample.map(|sample| sample as f32 / full_scale))
        .collect::<Result<Vec<f32>, claxon::Error>>()
        .map_err(describe)?;
    Ok((samples, stream_info.sample_rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At least this many clips in every language, like the guidance model
    /// evals' cases.
    const MINIMUM_CLIPS_PER_LANGUAGE: usize = 3;

    fn clips_directory() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("clips")
    }

    #[test]
    fn every_language_of_the_desktop_app_has_its_clips() {
        // Exercise
        let clip_entries = read_clip_entries(&clips_directory()).unwrap();

        // Verify
        for language in Language::ALL {
            let clip_count =
                clip_entries.iter().filter(|clip_entry| clip_entry.language == language_name(language)).count();
            assert!(clip_count >= MINIMUM_CLIPS_PER_LANGUAGE, "{} has {clip_count} clips", language_name(language));
        }
    }

    #[test]
    fn every_listed_clip_has_its_audio() {
        // Exercise
        let clip_entries = read_clip_entries(&clips_directory()).unwrap();

        // Verify
        for clip_entry in clip_entries {
            assert!(clips_directory().join(format!("{}.flac", clip_entry.name)).is_file(), "{}", clip_entry.name);
        }
    }

    #[test]
    fn every_clip_decodes_into_mono_audio_at_16_khz() {
        // Exercise
        let clips = load_clips(&clips_directory(), None).unwrap();

        // Verify
        // load_clips refuses a file of more than one channel. 16 kHz is what
        // make-clips.sh writes, and what Gemini takes without resampling.
        for clip in clips {
            assert!(!clip.samples.is_empty(), "{}", clip.name);
            assert_eq!(clip.sample_rate, 16_000, "{}", clip.name);
        }
    }

    #[test]
    fn every_listed_clip_has_a_language_of_the_desktop_app() {
        // Exercise
        let clip_entries = read_clip_entries(&clips_directory()).unwrap();

        // Verify
        for clip_entry in clip_entries {
            assert!(clip_language(&clip_entry.language).is_ok(), "{}", clip_entry.name);
        }
    }
}
