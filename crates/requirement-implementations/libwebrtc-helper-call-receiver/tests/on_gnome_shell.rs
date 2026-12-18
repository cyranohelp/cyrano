//! Tests against GNOME Shell on Wayland, with PipeWire and GNOME's desktop
//! portal, and Cyrano's `.desktop` file and command where the `.deb` installs
//! them, so that the portal registers the app ID. `scripts/gnome-shell-tests.sh`
//! runs them, one at a time, in a headless GNOME Shell in unsafe mode, which
//! lets them answer the portal's "Share Screen" dialog from a virtual
//! keyboard. The helper's side of the remote support session is a peer
//! connection of libwebrtc in the test, which signals through channels, and
//! finds the desktop app's side through the candidates of this computer.
#![cfg(target_os = "linux")]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_desktop_portal::register_app_id;
use cyrano_gnome_shell_testing::{FIRST_MONITOR_HEIGHT, FIRST_MONITOR_WIDTH, GnomeShell, LayoutMode, PortalDialog};
use cyrano_libwebrtc_helper_call_receiver::{
    LibwebrtcRemoteSupportSession, RemoteSupportSessionSignaling, ScreenVideoSource, SignalFromHelper, SignalToHelper,
};
use cyrano_screen_cast::{PrimaryDisplayGeometry, ScreenCastPortal};
use futures_lite::StreamExt;
use libwebrtc::prelude::{
    AnswerOptions, ContinualGatheringPolicy, IceGatheringState, MediaStreamTrack, PeerConnection,
    PeerConnectionFactory, RtcConfiguration, RtcVideoTrack, SdpType, SessionDescription,
};
use libwebrtc::video_stream::native::NativeVideoStream;
use tokio::runtime::Runtime;
use zbus::Connection;

/// The title of the screen cast portal's dialog, and the mnemonic of its
/// Share button.
const SHARE_SCREEN_DIALOG_TITLE: &str = "Share Screen";
const SHARE_MNEMONIC: char = 's';
/// How long the portal may take to show its dialog, starting on demand.
const DIALOG_TIMEOUT: Duration = Duration::from_secs(20);
/// How long each step of the signaling and of the connection may take.
const STEP_TIMEOUT: Duration = Duration::from_secs(20);

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn under_wayland_the_helper_receives_the_video_of_the_primary_display_in_its_own_pixels() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let token_directory = tempfile::tempdir().unwrap();
    let connection = zbus::block_on(Connection::session()).unwrap();
    register_app_id(&connection).unwrap();
    let screen_cast_portal =
        ScreenCastPortal::new(connection, token_directory.path().join("screen-cast-restore-token"), || {
            Ok(primary_display_geometry(&GnomeShell::connect()))
        });
    let (signal_from_helper_sender, signal_from_helper_receiver) = mpsc::channel();
    let (signal_to_helper_sender, signal_to_helper_receiver) = mpsc::channel();
    let channel_signaling = ChannelSignaling { signal_from_helper_receiver, signal_to_helper_sender };
    let helper_peer = HelperPeer::open();

    // Exercise
    let _remote_support_session = LibwebrtcRemoteSupportSession::start(
        move || Ok(Box::new(channel_signaling)),
        Vec::new(),
        false,
        ScreenVideoSource::ScreenCastPortal(Arc::new(screen_cast_portal)),
    );
    signal_from_helper_sender.send(SignalFromHelper::Ready).unwrap();
    let Ok(SignalToHelper::Offer { sdp: offer_sdp }) = signal_to_helper_receiver.recv_timeout(STEP_TIMEOUT) else {
        panic!("the desktop app's side sent no offer");
    };
    signal_from_helper_sender.send(SignalFromHelper::Answer { sdp: helper_peer.answer(&offer_sdp) }).unwrap();
    PortalDialog::shown(&gnome_shell, SHARE_SCREEN_DIALOG_TITLE, DIALOG_TIMEOUT)
        .expect("the portal showed no dialog")
        .press_button(SHARE_MNEMONIC);
    let video_frame_size =
        helper_peer.video_frame_size_until((FIRST_MONITOR_WIDTH as u32, FIRST_MONITOR_HEIGHT as u32));

    // Verify
    assert_eq!(video_frame_size, Some((FIRST_MONITOR_WIDTH as u32, FIRST_MONITOR_HEIGHT as u32)));
}

/// Where GNOME Shell's primary display is in its logical layout, and its size
/// in its own pixels.
fn primary_display_geometry(gnome_shell: &GnomeShell) -> PrimaryDisplayGeometry {
    let words = gnome_shell.eval(
        "const display = global.display; const primary = display.get_primary_monitor();
         const geometry = display.get_monitor_geometry(primary); const scale = display.get_monitor_scale(primary);
         [geometry.x, geometry.y, geometry.width * scale, geometry.height * scale, scale].join(' ')",
    );
    let numbers: Vec<f64> = words.trim_matches('"').split(' ').map(|number| number.parse().unwrap()).collect();
    PrimaryDisplayGeometry {
        logical_x: numbers[0] as i32,
        logical_y: numbers[1] as i32,
        pixel_width: numbers[2].round() as u32,
        pixel_height: numbers[3].round() as u32,
        scale: numbers[4],
    }
}

/// The signaling of the remote support session through channels to the
/// test.
struct ChannelSignaling {
    signal_from_helper_receiver: Receiver<SignalFromHelper>,
    signal_to_helper_sender: Sender<SignalToHelper>,
}

impl RemoteSupportSessionSignaling for ChannelSignaling {
    fn send(&mut self, signal: SignalToHelper) -> Result<(), String> {
        // The test may have stopped listening as it ends.
        let _ = self.signal_to_helper_sender.send(signal);
        Ok(())
    }

    fn receive(&mut self, timeout: Duration) -> Result<Option<SignalFromHelper>, String> {
        Ok(self.signal_from_helper_receiver.recv_timeout(timeout).ok())
    }
}

/// The helper's side of the remote support session: a peer connection that
/// answers the offer and receives the screen's video.
struct HelperPeer {
    runtime: Runtime,
    _factory: PeerConnectionFactory,
    peer_connection: PeerConnection,
    gathered_candidates: Arc<Mutex<Vec<String>>>,
    gathering_complete: Arc<AtomicBool>,
    video_track_receiver: Receiver<RtcVideoTrack>,
}

impl HelperPeer {
    fn open() -> HelperPeer {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let factory = PeerConnectionFactory::default();
        let mut configuration = RtcConfiguration::default();
        configuration.continual_gathering_policy = ContinualGatheringPolicy::GatherOnce;
        let peer_connection = factory.create_peer_connection(configuration).unwrap();
        let gathered_candidates = Arc::new(Mutex::new(Vec::new()));
        let candidates_to_gather = Arc::clone(&gathered_candidates);
        peer_connection.on_ice_candidate(Some(Box::new(move |ice_candidate| {
            // The answer bundles its media sections on the first one's
            // transport.
            if ice_candidate.sdp_mline_index() == 0 {
                candidates_to_gather.lock().unwrap_or_else(PoisonError::into_inner).push(ice_candidate.candidate());
            }
        })));
        let gathering_complete = Arc::new(AtomicBool::new(false));
        let gathering_completed = Arc::clone(&gathering_complete);
        peer_connection.on_ice_gathering_state_change(Some(Box::new(move |gathering_state| {
            if gathering_state == IceGatheringState::Complete {
                gathering_completed.store(true, Ordering::Relaxed);
            }
        })));
        let (video_track_sender, video_track_receiver) = mpsc::channel();
        peer_connection.on_track(Some(Box::new(move |track_event| {
            if let MediaStreamTrack::Video(video_track) = track_event.track {
                let _ = video_track_sender.send(video_track);
            }
        })));
        HelperPeer {
            runtime,
            _factory: factory,
            peer_connection,
            gathered_candidates,
            gathering_complete,
            video_track_receiver,
        }
    }

    /// The answer to `offer_sdp`, with the candidates that this side
    /// gathered.
    fn answer(&self, offer_sdp: &str) -> String {
        let offer = SessionDescription::parse(offer_sdp, SdpType::Offer).unwrap();
        self.runtime.block_on(self.peer_connection.set_remote_description(offer)).unwrap();
        let answer = self.runtime.block_on(self.peer_connection.create_answer(AnswerOptions::default())).unwrap();
        let answer_sdp = answer.to_string();
        self.runtime.block_on(self.peer_connection.set_local_description(answer)).unwrap();
        let gathering_started = Instant::now();
        while !self.gathering_complete.load(Ordering::Relaxed) {
            assert!(gathering_started.elapsed() < STEP_TIMEOUT, "the helper's side gathered no candidates");
            thread::sleep(Duration::from_millis(20));
        }
        let candidates = self.gathered_candidates.lock().unwrap_or_else(PoisonError::into_inner).clone();
        sdp_with_candidates(&answer_sdp, &candidates)
    }

    /// Waits for the video's frames until one of `expected_size` arrives,
    /// within [`STEP_TIMEOUT`] from the first: its size then, or that of the
    /// last frame received, or none without one.
    fn video_frame_size_until(&self, expected_size: (u32, u32)) -> Option<(u32, u32)> {
        let video_track = self.video_track_receiver.recv_timeout(STEP_TIMEOUT).expect("no video track arrived");
        let mut native_video_stream = NativeVideoStream::new(video_track);
        // The first frame comes once the user has answered the dialog.
        let first_frame_timeout = DIALOG_TIMEOUT + STEP_TIMEOUT;
        self.runtime.block_on(async {
            let mut last_size = None;
            let mut deadline = tokio::time::Instant::now() + first_frame_timeout;
            while let Ok(Some(video_frame)) = tokio::time::timeout_at(deadline, native_video_stream.next()).await {
                if last_size.is_none() {
                    deadline = tokio::time::Instant::now() + STEP_TIMEOUT;
                }
                last_size = Some((video_frame.buffer.width(), video_frame.buffer.height()));
                if last_size == Some(expected_size) {
                    break;
                }
            }
            last_size
        })
    }
}

/// `sdp` with `candidates` at the end of its first media section, which every
/// section bundles on.
fn sdp_with_candidates(sdp: &str, candidates: &[String]) -> String {
    let mut lines: Vec<String> = sdp.lines().filter(|line| !line.is_empty()).map(str::to_owned).collect();
    let first_media_section = lines.iter().position(|line| line.starts_with("m=")).unwrap();
    let first_media_section_end = lines[first_media_section + 1..]
        .iter()
        .position(|line| line.starts_with("m="))
        .map_or(lines.len(), |position| first_media_section + 1 + position);
    lines.splice(
        first_media_section_end..first_media_section_end,
        candidates.iter().map(|candidate| format!("a={candidate}")),
    );
    lines.join("\r\n") + "\r\n"
}
