use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::Context;

/// How often the watchdog wakes the windows.
const WAKE_INTERVAL: Duration = Duration::from_secs(3);
/// The windows draw a frame within milliseconds of being woken: none after
/// this long means that their thread is stuck, or that eframe skips them.
const STALLED_AFTER: Duration = Duration::from_secs(10);

/// When the windows' thread last ran eframe's logic and last drew a frame, in
/// milliseconds since the watchdog started.
struct Heartbeats {
    started_at: Instant,
    logic_at: AtomicU64,
    frame_at: AtomicU64,
}

impl Heartbeats {
    fn now(&self) -> u64 {
        u64::try_from(self.started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// Logs when the windows stop drawing frames, and when they draw again: it
/// wakes them every few seconds, as the AI support session's changes do, and
/// each logic pass and frame beats. Logic that runs without frames means that
/// eframe skips the overlay, which it takes for hidden; neither, that the
/// windows' thread is stuck.
pub(crate) struct FrameWatchdog {
    heartbeats: Arc<Heartbeats>,
}

impl FrameWatchdog {
    pub(crate) fn start(context: &Context) -> FrameWatchdog {
        let now = Instant::now();
        let heartbeats =
            Arc::new(Heartbeats { started_at: now, logic_at: AtomicU64::new(0), frame_at: AtomicU64::new(0) });
        let watched_heartbeats = Arc::clone(&heartbeats);
        let wake_context = context.clone();
        let spawned = thread::Builder::new().name("frame-watchdog".to_string()).spawn(move || {
            let mut stalled = false;
            loop {
                wake_context.request_repaint();
                thread::sleep(WAKE_INTERVAL);
                let now = watched_heartbeats.now();
                let since_frame =
                    Duration::from_millis(now.saturating_sub(watched_heartbeats.frame_at.load(Ordering::Relaxed)));
                let since_logic =
                    Duration::from_millis(now.saturating_sub(watched_heartbeats.logic_at.load(Ordering::Relaxed)));
                match (stalled, since_frame >= STALLED_AFTER) {
                    (false, true) => {
                        eprintln!(
                            "cyrano: the windows have drawn no frame for {} s; eframe's logic last ran {:.1} s ago",
                            since_frame.as_secs(),
                            since_logic.as_secs_f32()
                        );
                        stalled = true;
                    }
                    (true, false) => {
                        eprintln!("cyrano: the windows draw again");
                        stalled = false;
                    }
                    (false, false) | (true, true) => {}
                }
            }
        });
        if let Err(error) = spawned {
            eprintln!("cyrano: the watchdog of the windows' frames: {error}");
        }
        FrameWatchdog { heartbeats }
    }

    pub(crate) fn beat_logic(&self) {
        self.heartbeats.logic_at.store(self.heartbeats.now(), Ordering::Relaxed);
    }

    pub(crate) fn beat_frame(&self) {
        self.heartbeats.frame_at.store(self.heartbeats.now(), Ordering::Relaxed);
    }
}
