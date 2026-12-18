use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cyrano_libwebrtc_helper_call_receiver::UserProfile;
use cyrano_relay_client::{PassedMessage, RelayClient};
use cyrano_support_protocol::{DesktopAppPairing, DesktopAppPairingStep, Nameplate, PairingError, SupportKey};

use crate::remote_support::pairing_end::PairingEnd;

/// How long each wait for the relay server lasts, between looks at whether
/// the pairing was cancelled.
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Gives a new support key to a helper's support app by pairing, through the
/// relay server at `relay_url`, as `docs/support-protocol.md` specifies: it
/// opens a nameplate, shows the pairing code with `show_pairing_code`, and runs the
/// desktop app's side of the pairing, from the user of `user_profile`, whose
/// name and photo the support key's box carries. It gives how the pairing
/// ended: with the support key that the support app received, with a wrong
/// code typed or the support app gone, when the pairing code's 10 minutes ran
/// out, or once `cancelled` was set. A wrong code draws no new one, which would
/// give whoever races for the nameplates a new guess: the user asks for a code
/// again instead.
pub(crate) fn pair_support_key(
    relay_url: &str,
    user_profile: &UserProfile,
    show_pairing_code: &dyn Fn(String),
    cancelled: &AtomicBool,
) -> Result<PairingEnd, String> {
    let relay_client = RelayClient::connect(relay_url).map_err(|error| error.to_string())?;
    let nameplate = relay_client
        .open_nameplate()
        .map_err(|error| error.to_string())?
        .ok_or("the relay server has no free nameplate")?;
    let support_key = SupportKey::generate();
    let mut desktop_app_pairing =
        DesktopAppPairing::new(nameplate, support_key.clone(), user_profile.name.clone(), user_profile.photo.clone());
    show_pairing_code(desktop_app_pairing.pairing_code().to_string());
    let nameplate_pairing = NameplatePairing { relay_client: &relay_client, nameplate };
    let pairing_end = nameplate_pairing.pair(&mut desktop_app_pairing, support_key, cancelled);
    // The nameplate is done with either way, and the relay server forgets it
    // on its own when this fails.
    let _ = relay_client.close_nameplate(nameplate);
    pairing_end
}

/// The pairing's nameplate, open.
struct NameplatePairing<'a> {
    relay_client: &'a RelayClient,
    nameplate: Nameplate,
}

impl NameplatePairing<'_> {
    /// Runs `desktop_app_pairing`, which gives `support_key`, on the nameplate
    /// until it ends.
    fn pair(
        &self,
        desktop_app_pairing: &mut DesktopAppPairing,
        support_key: SupportKey,
        cancelled: &AtomicBool,
    ) -> Result<PairingEnd, String> {
        // As long as the relay server keeps the nameplate.
        let deadline = Instant::now() + Nameplate::LIFETIME;
        if !self.send(desktop_app_pairing.start_payload())? {
            return Ok(PairingEnd::Expired);
        }
        loop {
            if cancelled.load(Ordering::Relaxed) {
                return Ok(PairingEnd::Cancelled);
            }
            if Instant::now() >= deadline {
                return Ok(PairingEnd::Expired);
            }
            let payload = match self.relay_client.receive(POLL_INTERVAL).map_err(|error| error.to_string())? {
                Some(PassedMessage::NameplatePayload { nameplate, payload }) if nameplate == self.nameplate => payload,
                // The support app closes the nameplate when the support key's
                // box does not open: a wrong code.
                Some(PassedMessage::NameplateClosed { nameplate }) if nameplate == self.nameplate => {
                    return Ok(PairingEnd::WrongPairingCode);
                }
                Some(
                    PassedMessage::NameplatePayload { .. }
                    | PassedMessage::NameplateClosed { .. }
                    | PassedMessage::RoomMessage(_),
                )
                | None => continue,
            };
            match desktop_app_pairing.receive(&payload) {
                Ok(DesktopAppPairingStep::Send(payload)) => {
                    // The support app left before the key's box.
                    if !self.send(payload)? {
                        return Ok(PairingEnd::WrongPairingCode);
                    }
                }
                Ok(DesktopAppPairingStep::KeyReceived) => return Ok(PairingEnd::KeyReceived { support_key }),
                Err(PairingError::WrongPairingCode) => return Ok(PairingEnd::WrongPairingCode),
                Err(error @ (PairingError::UnexpectedStep | PairingError::InvalidPayload(_))) => {
                    return Err(error.to_string());
                }
            }
        }
    }

    /// Sends `payload` to the nameplate: whether it is still open.
    fn send(&self, payload: String) -> Result<bool, String> {
        self.relay_client.send_nameplate(self.nameplate, payload).map_err(|error| error.to_string())
    }
}

/// Against a local relay server in the test's process, on a free port, with
/// the support app's side of the pairing in a thread of its own.
#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::mpsc::{self, Receiver};
    use std::thread::{self, JoinHandle};

    use cyrano_relay_server::LocalRelayServer;
    use cyrano_support_protocol::{PairingCode, SupportAppPairing, SupportAppPairingStep, UserName, UserPhoto};

    use super::*;

    fn start_local_relay_server() -> LocalRelayServer {
        LocalRelayServer::start("127.0.0.1:0".parse().unwrap()).unwrap()
    }

    /// Plays the support app's side of a pairing: it joins the nameplate of
    /// `pairing_code` on the relay server at `relay_url` and gives the
    /// support key that it receives, with the user's photo, or the error that
    /// ended the pairing, after which it closes the nameplate, as a support
    /// app does.
    fn receive_support_key(
        relay_url: &str,
        pairing_code: PairingCode,
    ) -> Result<(SupportKey, Option<UserPhoto>), PairingError> {
        let relay_client = RelayClient::connect(relay_url).unwrap();
        let nameplate = pairing_code.nameplate();
        assert!(relay_client.join_nameplate(nameplate).unwrap(), "no desktop app has the nameplate open");
        let mut support_app_pairing = SupportAppPairing::new(pairing_code);
        let received = loop {
            let payload = match relay_client.receive(Duration::from_secs(10)).unwrap() {
                Some(PassedMessage::NameplatePayload { payload, .. }) => payload,
                Some(PassedMessage::NameplateClosed { .. }) => break Err(PairingError::UnexpectedStep),
                Some(PassedMessage::RoomMessage(_)) => continue,
                None => panic!("the desktop app stopped pairing"),
            };
            match support_app_pairing.receive(&payload) {
                Ok(SupportAppPairingStep::Send(payload)) => {
                    relay_client.send_nameplate(nameplate, payload).unwrap();
                }
                Ok(SupportAppPairingStep::KeyReceived { support_key, user_photo, received_payload, .. }) => {
                    relay_client.send_nameplate(nameplate, received_payload).unwrap();
                    break Ok((support_key, user_photo));
                }
                Err(error) => break Err(error),
            }
        };
        // The desktop app may have closed it first.
        let _ = relay_client.close_nameplate(nameplate);
        received
    }

    /// Pairs a support key on a thread of its own, which gives its
    /// result; the pairing codes it shows are sent on `pairing_codes`.
    fn start_pairing(
        relay_url: String,
        user_profile: UserProfile,
        cancelled: Arc<AtomicBool>,
    ) -> (Receiver<String>, JoinHandle<Result<PairingEnd, String>>) {
        let (pairing_code_sender, pairing_codes) = mpsc::channel();
        let pairing = thread::spawn(move || {
            let show_pairing_code = |pairing_code: String| {
                let _ = pairing_code_sender.send(pairing_code);
            };
            pair_support_key(&relay_url, &user_profile, &show_pairing_code, &cancelled)
        });
        (pairing_codes, pairing)
    }

    /// The pairing code `pairing_code` with its last digit changed.
    fn wrong_pairing_code(pairing_code: &str) -> PairingCode {
        let mut digits: Vec<char> = pairing_code.chars().filter(char::is_ascii_digit).collect();
        let last_digit = digits.pop().unwrap().to_digit(10).unwrap();
        digits.push(char::from_digit((last_digit + 1) % 10, 10).unwrap());
        PairingCode::parse(&digits.into_iter().collect::<String>()).unwrap()
    }

    #[test]
    fn pairing_gives_the_support_app_the_desktop_apps_support_key() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let cancelled = Arc::new(AtomicBool::new(false));
        let (pairing_codes, pairing) = start_pairing(
            local_relay_server.url().to_string(),
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            cancelled,
        );
        let pairing_code = pairing_codes.recv_timeout(Duration::from_secs(5)).unwrap();

        // Exercise
        let received_support_key =
            receive_support_key(local_relay_server.url(), PairingCode::parse(&pairing_code).unwrap());
        let pairing_end = pairing.join().unwrap();

        // Verify
        let paired_support_key = match pairing_end.unwrap() {
            PairingEnd::KeyReceived { support_key } => Some(support_key.to_text()),
            PairingEnd::WrongPairingCode | PairingEnd::Expired | PairingEnd::Cancelled => None,
        };
        assert_eq!(paired_support_key, Some(received_support_key.unwrap().0.to_text()));
    }

    #[test]
    fn pairing_gives_the_support_app_the_users_photo() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let cancelled = Arc::new(AtomicBool::new(false));
        let user_photo = UserPhoto::parse(vec![0xFF, 0xD8, 0xFF, 0xE0]).unwrap();
        let user_profile = UserProfile { name: UserName::parse("Goda").unwrap(), photo: Some(user_photo.clone()) };
        let (pairing_codes, _pairing) = start_pairing(local_relay_server.url().to_string(), user_profile, cancelled);
        let pairing_code = pairing_codes.recv_timeout(Duration::from_secs(5)).unwrap();

        // Exercise
        let received = receive_support_key(local_relay_server.url(), PairingCode::parse(&pairing_code).unwrap());

        // Verify
        assert_eq!(received.map(|(_, received_user_photo)| received_user_photo), Ok(Some(user_photo)));
    }

    #[test]
    fn a_wrong_pairing_code_ends_the_pairing_as_a_wrong_code_rather_than_as_expired() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let cancelled = Arc::new(AtomicBool::new(false));
        let (pairing_codes, pairing) = start_pairing(
            local_relay_server.url().to_string(),
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            cancelled,
        );
        let pairing_code = pairing_codes.recv_timeout(Duration::from_secs(5)).unwrap();

        // Exercise
        let _ = receive_support_key(local_relay_server.url(), wrong_pairing_code(&pairing_code));
        let pairing_end = pairing.join().unwrap();

        // Verify
        assert!(matches!(pairing_end, Ok(PairingEnd::WrongPairingCode)));
    }

    #[test]
    fn a_wrong_pairing_code_shows_no_new_one() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let cancelled = Arc::new(AtomicBool::new(false));
        let (pairing_codes, pairing) = start_pairing(
            local_relay_server.url().to_string(),
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            cancelled,
        );
        let pairing_code = pairing_codes.recv_timeout(Duration::from_secs(5)).unwrap();

        // Exercise
        let _ = receive_support_key(local_relay_server.url(), wrong_pairing_code(&pairing_code));
        pairing.join().unwrap().unwrap();

        // Verify
        assert!(pairing_codes.try_recv().is_err());
    }

    #[test]
    fn cancelling_ends_the_pairing_as_cancelled() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let cancelled = Arc::new(AtomicBool::new(false));
        let (pairing_codes, pairing) = start_pairing(
            local_relay_server.url().to_string(),
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            Arc::clone(&cancelled),
        );
        pairing_codes.recv_timeout(Duration::from_secs(5)).unwrap();

        // Exercise
        cancelled.store(true, Ordering::Relaxed);
        let pairing_end = pairing.join().unwrap();

        // Verify
        assert!(matches!(pairing_end, Ok(PairingEnd::Cancelled)));
    }

    #[test]
    fn cancelling_closes_the_pairing_codes_nameplate() {
        // Setup SUT
        let local_relay_server = start_local_relay_server();
        let cancelled = Arc::new(AtomicBool::new(false));
        let (pairing_codes, pairing) = start_pairing(
            local_relay_server.url().to_string(),
            UserProfile { name: UserName::parse("Goda").unwrap(), photo: None },
            Arc::clone(&cancelled),
        );
        let pairing_code = PairingCode::parse(&pairing_codes.recv_timeout(Duration::from_secs(5)).unwrap()).unwrap();

        // Exercise
        cancelled.store(true, Ordering::Relaxed);
        pairing.join().unwrap().unwrap();
        let support_app = RelayClient::connect(local_relay_server.url()).unwrap();
        let joined = support_app.join_nameplate(pairing_code.nameplate()).unwrap();

        // Verify
        assert!(!joined);
    }
}
