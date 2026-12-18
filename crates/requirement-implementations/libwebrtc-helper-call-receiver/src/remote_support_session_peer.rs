use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use cyrano_ai_support_session::RemoteSupportSessionState;
use libwebrtc::peer_connection_factory::native::PeerConnectionFactoryExt;
use libwebrtc::prelude::{
    ContinualGatheringPolicy, DataChannel, DataChannelState, MediaStreamTrack, OfferOptions, PeerConnection,
    PeerConnectionFactory, RtcAudioTrack, RtcConfiguration, SdpType, SessionDescription, VideoResolution,
};
use libwebrtc::stats::RtcStats;
use libwebrtc::video_source::native::NativeVideoSource;
use tokio::runtime::Runtime;

use crate::IceServer;
use crate::ice_gathering::IceGathering;
use crate::microphone_channel::MicrophoneChannel;
use crate::open_pointer_channel::open_pointer_channel;
use crate::remote_support_session_state_changes::RemoteSupportSessionStateChanges;
use crate::screen_video::screen_video_capture::ScreenshotSize;
use crate::sdp_with_candidates::sdp_with_candidates;

/// The one media stream of a remote support session, so that the support app receives
/// the screen and the voice together.
const STREAM_ID: &str = "remote-support-session";

/// The desktop app's side of a remote support session's peer connection: the screen's
/// video, the microphone and the playing of the helper's voice, and the
/// data channels of their pointer and both microphones' states. The remote
/// support session's thread owns it.
pub(crate) struct RemoteSupportSessionPeer {
    /// Drives the futures of libwebrtc's bindings, and the task that its
    /// video source spawns.
    runtime: Runtime,
    factory: PeerConnectionFactory,
    peer_connection: PeerConnection,
    microphone_track: RtcAudioTrack,
    /// Whether the microphone's track is enabled, as last set.
    microphone_enabled: Cell<bool>,
    video_source: NativeVideoSource,
    _pointer_channel: DataChannel,
    microphone_channel: MicrophoneChannel,
    ice_gathering: IceGathering,
}

impl RemoteSupportSessionPeer {
    /// Opens the peer connection, with the microphone closed until
    /// `apply_microphone_on` opens it.
    pub(crate) fn open(
        ice_servers: &[IceServer],
        remote_support_session_state: &Arc<Mutex<RemoteSupportSessionState>>,
        screenshot_size: &ScreenshotSize,
    ) -> Result<RemoteSupportSessionPeer, String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .map_err(|error| format!("the remote support session's runtime did not start: {error}"))?;
        let factory = PeerConnectionFactory::default();
        // libwebrtc's own audio devices, as in a browser: its audio
        // processing cancels the echo of the helper's voice only in
        // audio that it records and plays itself, knowing the delay between
        // the two. The microphone requirement gives chunks of audio at no
        // known time, and playing with cpal would hide the played audio from
        // the canceller. A muted microphone stays closed.
        factory.set_adm_recording_enabled(false);
        factory.set_adm_playout_enabled(true);
        if !factory.acquire_platform_adm() {
            return Err("the audio devices did not open".to_owned());
        }
        let mut configuration = RtcConfiguration::default();
        configuration.ice_servers = ice_servers
            .iter()
            .map(|ice_server| libwebrtc::prelude::IceServer {
                urls: ice_server.urls.clone(),
                username: ice_server.username.clone(),
                password: ice_server.credential.clone(),
            })
            .collect();
        // Gathering ends, and the offer carries every candidate.
        configuration.continual_gathering_policy = ContinualGatheringPolicy::GatherOnce;
        let peer_connection = factory.create_peer_connection(configuration).map_err(describe)?;
        // On until the helper's support app says otherwise: it turns the
        // microphone on as it joins, unless it has none.
        let helper_microphone_on = Arc::new(AtomicBool::new(true));
        let changed_remote_support_session_state = Arc::clone(remote_support_session_state);
        let connected_helper_microphone_on = Arc::clone(&helper_microphone_on);
        peer_connection.on_connection_state_change(Some(Box::new(move |connection_state| {
            let mut remote_support_session_state =
                changed_remote_support_session_state.lock().unwrap_or_else(PoisonError::into_inner);
            remote_support_session_state
                .connection_changed(connection_state, connected_helper_microphone_on.load(Ordering::Relaxed));
        })));
        let ice_gathering = IceGathering::watch(&peer_connection);

        // With echo cancellation, noise suppression and gain control.
        let microphone_track = factory.create_device_audio_track("microphone");
        microphone_track.set_enabled(false);
        peer_connection.add_track(MediaStreamTrack::Audio(microphone_track.clone()), &[STREAM_ID]).map_err(describe)?;
        // The source spawns a task on the current runtime.
        let video_source = {
            let _runtime_context = runtime.enter();
            NativeVideoSource::new(VideoResolution::default(), true)
        };
        let video_track = factory.create_video_track("screen", video_source.clone());
        peer_connection.add_track(MediaStreamTrack::Video(video_track), &[STREAM_ID]).map_err(describe)?;
        let pointer_channel =
            open_pointer_channel(&peer_connection, remote_support_session_state, screenshot_size).map_err(describe)?;
        let microphone_channel =
            MicrophoneChannel::open(&peer_connection, remote_support_session_state, &helper_microphone_on)
                .map_err(describe)?;
        for data_channel in [&pointer_channel, microphone_channel.data_channel()] {
            let closed_remote_support_session_state = Arc::clone(remote_support_session_state);
            data_channel.on_state_change(Some(Box::new(move |data_channel_state| {
                if data_channel_state == DataChannelState::Closed {
                    closed_remote_support_session_state
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .data_channel_closed();
                }
            })));
        }

        Ok(RemoteSupportSessionPeer {
            runtime,
            factory,
            peer_connection,
            microphone_track,
            microphone_enabled: Cell::new(false),
            video_source,
            _pointer_channel: pointer_channel,
            microphone_channel,
            ice_gathering,
        })
    }

    /// The offer's SDP, once every candidate has been gathered. None when
    /// the remote support session of `remote_support_session_state` is over
    /// meanwhile.
    pub(crate) fn offer(
        &self,
        remote_support_session_state: &Mutex<RemoteSupportSessionState>,
    ) -> Result<Option<String>, String> {
        let offer = self
            .runtime
            .block_on(self.peer_connection.create_offer(OfferOptions {
                ice_restart: false,
                // Both send and receive audio.
                offer_to_receive_audio: None,
                // The support app only receives the screen.
                offer_to_receive_video: Some(false),
            }))
            .map_err(describe)?;
        let offer_sdp = offer.to_string();
        self.runtime.block_on(self.peer_connection.set_local_description(offer)).map_err(describe)?;
        Ok(self
            .ice_gathering
            .wait(remote_support_session_state)
            .map(|candidates| sdp_with_candidates(&offer_sdp, &candidates)))
    }

    pub(crate) fn apply_answer(&self, answer_sdp: &str) -> Result<(), String> {
        let answer = SessionDescription::parse(answer_sdp, SdpType::Answer).map_err(describe)?;
        self.runtime.block_on(self.peer_connection.set_remote_description(answer)).map_err(describe)
    }

    /// Mutes or unmutes the microphone as `microphone_on` says. Muting closes
    /// the microphone, so that the system no longer shows it in use. Only
    /// the remote support session's thread does it: opening the microphone waits for as long
    /// as macOS asks the user for the permission. A microphone that cannot
    /// open, as on a computer without one, stays closed: `microphone_on`
    /// turns off, so that it is tried again only when the user turns it on
    /// again, and `microphone_available` says whether it opened.
    pub(crate) fn apply_microphone_on(&self, microphone_on: &AtomicBool, microphone_available: &AtomicBool) {
        let on = microphone_on.load(Ordering::Relaxed);
        if self.microphone_enabled.get() == on {
            return;
        }
        if on {
            let opened = self.open_microphone();
            microphone_available.store(opened, Ordering::Relaxed);
            if !opened {
                eprintln!("cyrano: remote support session: the microphone did not open");
                microphone_on.store(false, Ordering::Relaxed);
                return;
            }
            self.microphone_track.set_enabled(true);
        } else {
            // A disabled track sends silence.
            self.microphone_track.set_enabled(false);
            self.factory.set_adm_recording_enabled(false);
        }
        self.microphone_enabled.set(on);
    }

    /// Tells the helper's support app whether the user's microphone is on:
    /// open, and unmuted. One that did not open is off.
    pub(crate) fn tell_user_microphone(&self) {
        self.microphone_channel.tell_user_microphone(self.microphone_enabled.get());
    }

    /// Starts recording from the default microphone, and says whether it
    /// could: not without one, nor when the system fails to open it, which
    /// leaves recording disabled.
    fn open_microphone(&self) -> bool {
        self.factory.set_adm_recording_enabled(true);
        // libwebrtc's own requests to record were ignored while the
        // microphone was off: they are not repeated.
        let recording = self.factory.recording_devices() > 0
            && (self.factory.recording_is_initialized() || self.factory.init_recording())
            && self.factory.start_recording();
        if !recording {
            self.factory.set_adm_recording_enabled(false);
        }
        recording
    }

    /// How loud the helper's voice is now, from 0 to 1, as libwebrtc
    /// measures the audio that it receives: none before any arrives, or if
    /// the statistics fail.
    pub(crate) fn helper_voice_level(&self) -> Option<f32> {
        let rtc_stats = self.runtime.block_on(self.peer_connection.get_stats()).ok()?;
        rtc_stats.into_iter().find_map(|rtc_stats| {
            let RtcStats::InboundRtp(inbound_rtp_stats) = rtc_stats else {
                return None;
            };
            (inbound_rtp_stats.stream.kind == "audio").then_some(inbound_rtp_stats.inbound.audio_level as f32)
        })
    }

    pub(crate) fn video_source(&self) -> NativeVideoSource {
        self.video_source.clone()
    }

    pub(crate) fn close(self) {
        self.peer_connection.close();
        self.factory.release_platform_adm();
    }
}

fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}
