use std::time::Duration;

use cyrano_ai_support_session::{
    ClickStep, Guidance, Helper, HelperVoice, ManualStep, PixelRect, RemoteSupportSessionState, RequirementError,
    Requirements, Screenshot, Step,
};
use cyrano_scripted_guidance_model::ScriptedGuidanceModel;
use cyrano_scripted_helper_call_receiver::ScriptedHelperCallReceiver;
use cyrano_scripted_microphone::ScriptedMicrophone;
use cyrano_scripted_screen_capturer::ScriptedScreenCapturer;
use cyrano_scripted_sound_effect_player::ScriptedSoundEffectPlayer;
use cyrano_scripted_speech_recognizer::ScriptedSpeechRecognizer;
use cyrano_scripted_speech_synthesizer::ScriptedSpeechSynthesizer;
use cyrano_system_clock::SystemClock;

use crate::native_requirements::native_pointer_observer::native_pointer_observer;
use crate::primary_display::PrimaryDisplay;

const REQUEST: &str = "Voglio scansionare un documento";
/// The request is heard again for each AI support session, this many times.
const AI_SUPPORT_SESSIONS: usize = 10;

/// Scripted requirements that walk through a whole AI support session on the real
/// windows, with the real pointer observer, where there is one; and Andrea
/// calls the user once, a while after the demo starts. They need no account
/// and no permission.
pub(crate) fn demo_requirements() -> Result<Requirements, RequirementError> {
    let primary_display = PrimaryDisplay::detect()?;
    let microphone = ScriptedMicrophone::new();
    microphone.set_levels(spoken_levels());
    let speech_recognizer = ScriptedSpeechRecognizer::with_delay(Duration::from_millis(800));
    // Each AI support session guides from the first step, however the last
    // one ended: through Cancel, or as Andrea's helper call, which may ring
    // at any step, was answered.
    let guidance_model = ScriptedGuidanceModel::answering_each_conversation_with(
        demo_guidance(&primary_display),
        Duration::from_millis(1500),
    );
    let heard_transcripts = heard_transcripts();
    let heard_transcripts: Vec<&str> = heard_transcripts.iter().map(String::as_str).collect();
    for _ in 0..AI_SUPPORT_SESSIONS {
        speech_recognizer.push_transcripts(&heard_transcripts, REQUEST);
    }
    let screen_capturer = ScriptedScreenCapturer::new();
    // The demo runs the real windows, so it hides them before captures only
    // where the real capturer would: on Linux alone, as macOS and Windows
    // leave them out of a capture.
    screen_capturer.set_shows_desktop_app(cfg!(target_os = "linux"));
    screen_capturer.push_screenshot(blank_screenshot(&primary_display));
    Ok(Requirements {
        guidance_model: Box::new(guidance_model),
        microphone: Box::new(microphone),
        speech_recognizer: Box::new(speech_recognizer),
        speech_synthesizer: Some(Box::new(ScriptedSpeechSynthesizer::echoing())),
        sound_effect_player: Box::new(ScriptedSoundEffectPlayer::new()),
        screen_capturer: Box::new(screen_capturer),
        pointer_observer: native_pointer_observer()?,
        // Its scripted answers come at once, before any input could make them
        // out of date.
        key_observer: None,
        clock: Box::new(SystemClock::new()),
        helper_call_receiver: Box::new(demo_helper_call_receiver(&primary_display)),
        // The demo never updates.
        update_installer: None,
    })
}

/// How long after the demo starts Andrea calls the user: it rings, in place
/// of a step or an indication too, or, while the desktop app listens,
/// transcribes, looks or checks, shows as missed once the panel is free.
const HELPER_CALL_DELAY: Duration = Duration::from_secs(20);

/// Andrea, who calls once: the remote support session that answers the
/// helper call connects, and ends when Andrea ends it. Meanwhile Andrea
/// speaks, clicks one spot, draws a rectangle, and mutes their microphone for
/// a while.
fn demo_helper_call_receiver(primary_display: &PrimaryDisplay) -> ScriptedHelperCallReceiver {
    let width = f64::from(primary_display.pixel_width);
    let height = f64::from(primary_display.pixel_height);
    let pointer_at_second = |second: f64| match second {
        7.0..13.0 => Some(PixelRect { x: width * 0.6, y: height * 0.45, width: 0.0, height: 0.0 }),
        13.0..19.0 => Some(PixelRect { x: width * 0.2, y: height * 0.6, width: width * 0.25, height: height * 0.15 }),
        _ => None,
    };
    let mut timeline = vec![(Duration::ZERO, RemoteSupportSessionState::Connecting)];
    for tenth in 40_u32..250 {
        let second = f64::from(tenth) / 10.0;
        let microphone_on = !(16.0..19.0).contains(&second);
        // Speech in bursts of two seconds, a second apart.
        let speaking = microphone_on && second % 3.0 < 2.0;
        let level = if speaking { 0.05 + 0.25 * ((second * 7.0).sin().abs() as f32) } else { 0.0 };
        timeline.push((
            Duration::from_millis(u64::from(tenth) * 100),
            RemoteSupportSessionState::Connected {
                pointer: pointer_at_second(second),
                helper_voice: HelperVoice { microphone_on, level },
            },
        ));
    }
    timeline.push((Duration::from_secs(25), RemoteSupportSessionState::Ended));
    let helper_call_receiver = ScriptedHelperCallReceiver::with_timeline(timeline);
    helper_call_receiver.schedule_helper_call(
        HELPER_CALL_DELAY,
        Helper { id: "demo-helper-andrea".to_string(), name: "Andrea".to_string(), photo: None },
    );
    helper_call_receiver
}

/// Half a second of quiet, then two seconds of speech.
fn spoken_levels() -> Vec<f32> {
    let quiet = std::iter::repeat_n(0.01, 30);
    let speech = (0..130).map(|poll| 0.06 + 0.22 * (poll as f32 * 0.7).sin().abs());
    quiet.chain(speech).collect()
}

/// What the speech recognizer hears, one transcript for each poll of the
/// AI support session, in step with the levels: nothing in the half second of quiet,
/// then one more word of the request every 30 polls.
fn heard_transcripts() -> Vec<String> {
    let words: Vec<&str> = REQUEST.split(' ').collect();
    let quiet = std::iter::repeat_n(String::new(), 40);
    let speech = (1..=words.len()).flat_map(|heard_words| std::iter::repeat_n(words[..heard_words].join(" "), 30));
    quiet.chain(speech).collect()
}

/// A click step, a manual step, a click step with the panel moved, and done.
fn demo_guidance(primary_display: &PrimaryDisplay) -> Vec<Guidance> {
    let width = f64::from(primary_display.pixel_width);
    let height = f64::from(primary_display.pixel_height);
    vec![
        Guidance::Step(Step::Click(ClickStep {
            instruction: "Fai doppio clic qui".to_string(),
            detail: Some("Si apre il programma dello scanner.".to_string()),
            target: PixelRect { x: width * 0.03, y: height * 0.30, width: width * 0.08, height: height * 0.12 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        })),
        Guidance::Step(Step::Manual(ManualStep {
            instruction: "Metti il foglio nello scanner, a faccia in giù.".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        })),
        Guidance::Step(Step::Click(ClickStep {
            instruction: "Clicca su «Scansiona»".to_string(),
            detail: Some("Lo scanner inizia a lavorare.".to_string()),
            target: PixelRect { x: width * 0.55, y: height * 0.40, width: width * 0.135, height: height * 0.075 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        })),
        Guidance::Done { message: Some("La scansione è pronta.".to_string()), announce: true },
    ]
}

fn blank_screenshot(primary_display: &PrimaryDisplay) -> Screenshot {
    let pixels = (primary_display.pixel_width * primary_display.pixel_height) as usize;
    Screenshot {
        width: primary_display.pixel_width,
        height: primary_display.pixel_height,
        rgba: [0x35, 0x59, 0x7A, 0xFF].repeat(pixels).into(),
        scale_factor: primary_display.scale_factor,
    }
}
