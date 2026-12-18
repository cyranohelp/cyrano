use cyrano_support_protocol::{ClientMessage, Nameplate, RequestId, ServerMessage};

use crate::relay_limits::{MAXIMUM_JOINED_NAMEPLATES, MAXIMUM_WAITING_PAYLOAD_LENGTH, MAXIMUM_WAITING_PAYLOADS};
use crate::{
    ConnectionId, JoinedNameplateRecording, OpenedNameplateRecording, RelayDelivery, RelayServer, RelayStorage,
    StorageFailure, WaitingPayloadAddition,
};

/// How many nameplates opening draws at most before it answers that none is
/// free. A draw finds a nameplate open as often as nameplates are open: on
/// an honest relay, a few pairings at once among 1,000, so that with 10 open
/// all 5 draws fail once in 10¹⁰ openings; with half of them held, once in
/// 32; with 90%, more often than not. No number of draws helps much against
/// someone who holds nearly all of them, and every draw costs a read, so
/// few bound what opening costs while they do.
const MAXIMUM_NAMEPLATE_DRAWS: usize = 5;

impl<Storage: RelayStorage, Delivery: RelayDelivery> RelayServer<Storage, Delivery> {
    /// `openNameplate`: a free nameplate, drawn at random, for 10 minutes.
    /// It then closes the one that the connection opened before, if any, so
    /// that one connection cannot hold every nameplate. Requests of one
    /// connection handled at once each claim one, but each records its own
    /// in the connection's record in place of the other's, and closes the
    /// one it replaced: the connection keeps the one recorded last.
    pub(crate) async fn open_nameplate(
        &self,
        connection_id: &ConnectionId,
        request_id: RequestId,
        now: u64,
    ) -> Result<(), StorageFailure> {
        let Some(nameplate) = self.claim_free_nameplate(connection_id, now).await? else {
            self.answer(connection_id, ServerMessage::NoNameplate { request_id }).await;
            return Ok(());
        };
        // The nameplate first, then the record: a failure between the two
        // leaves a nameplate that no record names, which expires on its own,
        // rather than a record of a nameplate that was never claimed.
        match self.storage.record_opened_nameplate(connection_id, nameplate).await? {
            OpenedNameplateRecording::Recorded { replaced_nameplate } => {
                // The connection may have claimed again the very nameplate
                // that it held, once expired.
                if let Some(replaced_nameplate) = replaced_nameplate.filter(|replaced| *replaced != nameplate) {
                    self.close_nameplate_of(connection_id, replaced_nameplate, now).await?;
                }
                self.answer(connection_id, ServerMessage::NameplateOpened { request_id, nameplate }).await;
            }
            // Its disconnection read a record without the nameplate, which
            // nobody would close otherwise; nobody is left to answer.
            OpenedNameplateRecording::ConnectionEnded => {
                self.close_nameplate_of(connection_id, nameplate, now).await?;
            }
        }
        Ok(())
    }

    /// Draws nameplates and claims the first one free, for `opener`: `None`
    /// when each of the [`MAXIMUM_NAMEPLATE_DRAWS`] draws found one open.
    async fn claim_free_nameplate(&self, opener: &ConnectionId, now: u64) -> Result<Option<Nameplate>, StorageFailure> {
        let expires_at = now + Nameplate::LIFETIME.as_millis() as u64;
        for _draw in 0..MAXIMUM_NAMEPLATE_DRAWS {
            let nameplate = (self.draw_nameplate)();
            // Read first, and claim only a nameplate that looks free: on
            // DynamoDB, a conditional write that fails is billed on the size
            // of the item that it found, which a waiting payload makes five
            // write units, over ten times the price of the two read units of
            // a strongly consistent read of it.
            if self.storage.nameplate(nameplate, now).await?.is_some() {
                continue;
            }
            if self.storage.claim_nameplate(nameplate, opener, expires_at, now).await? {
                return Ok(Some(nameplate));
            }
        }
        Ok(None)
    }

    /// `joinNameplate`: joins a nameplate that another connection opened
    /// and nobody joined, and receives the payloads that waited. A
    /// connection that has joined [`MAXIMUM_JOINED_NAMEPLATES`] already, as
    /// its record read for this request says, gets `rateLimited`.
    pub(crate) async fn join_nameplate(
        &self,
        connection_id: &ConnectionId,
        joined_nameplate_count: usize,
        request_id: RequestId,
        nameplate: Nameplate,
        now: u64,
    ) -> Result<(), StorageFailure> {
        if joined_nameplate_count >= MAXIMUM_JOINED_NAMEPLATES {
            self.answer(connection_id, ServerMessage::RateLimited { request_id }).await;
            return Ok(());
        }
        // Read first, as opening does, before a write that would fail.
        let opened_nameplate = self.storage.nameplate(nameplate, now).await?;
        let waiting_payloads = match opened_nameplate {
            Some(opened_nameplate) if opened_nameplate.can_be_joined_by(connection_id) => {
                self.storage.join_nameplate(nameplate, connection_id, now).await?
            }
            Some(_) | None => None,
        };
        let Some(waiting_payloads) = waiting_payloads else {
            self.answer(connection_id, ServerMessage::UnknownNameplate { request_id }).await;
            return Ok(());
        };
        // The nameplate first, then the record, as opening does.
        let recording =
            self.storage.record_joined_nameplate(connection_id, nameplate, MAXIMUM_JOINED_NAMEPLATES).await?;
        match recording {
            JoinedNameplateRecording::Recorded => {
                self.answer(connection_id, ServerMessage::NameplateJoined { request_id }).await;
                for payload in waiting_payloads {
                    self.answer(connection_id, ServerMessage::NameplatePayload { nameplate, payload }).await;
                }
            }
            // Joins of one connection handled at once all passed the check
            // above, on the record as it was: the record's own condition
            // keeps the cap, and the nameplate that it would not name is
            // closed, as the connection's disconnection could not find it.
            JoinedNameplateRecording::TooMany => {
                self.close_nameplate_of(connection_id, nameplate, now).await?;
                self.answer(connection_id, ServerMessage::RateLimited { request_id }).await;
            }
            // As for opening: its disconnection missed the nameplate.
            JoinedNameplateRecording::ConnectionEnded => {
                self.close_nameplate_of(connection_id, nameplate, now).await?;
            }
        }
        Ok(())
    }

    /// `sendNameplate`: passes the payload to the nameplate's other
    /// connection, or keeps it until one joins: one payload of at most 4 KiB.
    /// A longer one gets `tooLarge`, a second `rateLimited`. A connection
    /// that neither opened nor joined the nameplate gets `unknownNameplate`.
    pub(crate) async fn send_nameplate(
        &self,
        connection_id: &ConnectionId,
        request_id: RequestId,
        nameplate: Nameplate,
        payload: String,
        now: u64,
    ) -> Result<(), StorageFailure> {
        if payload.len() > ClientMessage::MAXIMUM_PAYLOAD_LENGTH {
            self.answer(connection_id, ServerMessage::TooLarge { request_id }).await;
            return Ok(());
        }
        let opened_nameplate = self.storage.nameplate(nameplate, now).await?;
        let Some(opened_nameplate) = opened_nameplate.filter(|opened| opened.has_member(connection_id)) else {
            self.answer(connection_id, ServerMessage::UnknownNameplate { request_id }).await;
            return Ok(());
        };
        let other_connection_id = match opened_nameplate.other_than(connection_id) {
            Some(other_connection_id) => Some(other_connection_id.clone()),
            None if payload.len() > MAXIMUM_WAITING_PAYLOAD_LENGTH => {
                self.answer(connection_id, ServerMessage::TooLarge { request_id }).await;
                return Ok(());
            }
            // Answered from the read, before a write that would fail, as
            // opening does; the write still refuses one that a concurrent
            // request kept meanwhile.
            None if opened_nameplate.waiting_payload_count >= MAXIMUM_WAITING_PAYLOADS => {
                self.answer(connection_id, ServerMessage::RateLimited { request_id }).await;
                return Ok(());
            }
            // The opener, before anyone joined, unless someone joins first.
            None => match self
                .storage
                .add_waiting_payload(nameplate, connection_id, payload.clone(), MAXIMUM_WAITING_PAYLOADS)
                .await?
            {
                WaitingPayloadAddition::Kept => None,
                WaitingPayloadAddition::TooMany => {
                    self.answer(connection_id, ServerMessage::RateLimited { request_id }).await;
                    return Ok(());
                }
                WaitingPayloadAddition::NotWaiting => self
                    .storage
                    .nameplate(nameplate, now)
                    .await?
                    .and_then(|opened_nameplate| opened_nameplate.other_than(connection_id).cloned()),
            },
        };
        if let Some(other_connection_id) = other_connection_id {
            self.answer(&other_connection_id, ServerMessage::NameplatePayload { nameplate, payload }).await;
        }
        self.answer(connection_id, ServerMessage::NameplateSent { request_id }).await;
        Ok(())
    }

    /// `closeNameplate`: closes a nameplate that the connection opened or
    /// joined, and tells the other. Closing one that is not the
    /// connection's, or no longer open, changes nothing.
    pub(crate) async fn close_nameplate(
        &self,
        connection_id: &ConnectionId,
        request_id: RequestId,
        nameplate: Nameplate,
        now: u64,
    ) -> Result<(), StorageFailure> {
        self.close_nameplate_of(connection_id, nameplate, now).await?;
        self.answer(connection_id, ServerMessage::NameplateClosed { request_id: Some(request_id), nameplate }).await;
        Ok(())
    }

    /// Closes `nameplate` for `connection_id`, which closed it or left, if
    /// it still opened or joined it, and tells the other connection. Of
    /// requests that close one nameplate at once, the one whose deletion
    /// takes it tells the other connection; the rest change nothing.
    pub(crate) async fn close_nameplate_of(
        &self,
        connection_id: &ConnectionId,
        nameplate: Nameplate,
        now: u64,
    ) -> Result<(), StorageFailure> {
        // Read first, as opening does, before a write that would fail.
        let opened_nameplate = self.storage.nameplate(nameplate, now).await?;
        if !opened_nameplate.is_some_and(|opened_nameplate| opened_nameplate.has_member(connection_id)) {
            return Ok(());
        }
        let Some(closed_nameplate) = self.storage.delete_nameplate(nameplate, connection_id, now).await? else {
            return Ok(());
        };
        if let Some(other_connection_id) = closed_nameplate.other_than(connection_id) {
            self.answer(other_connection_id, ServerMessage::NameplateClosed { request_id: None, nameplate }).await;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use cyrano_support_protocol::{ClientMessage, Nameplate, RequestId, ServerMessage};

    use crate::test_relay_server::TestRelayServer;

    /// Opens a nameplate on `connection`.
    fn open(test_relay_server: &TestRelayServer, connection: &str, now: u64) -> Nameplate {
        match &test_relay_server.request(connection, &ClientMessage::OpenNameplate { request_id: RequestId(100) }, now)
            [..]
        {
            [(_, ServerMessage::NameplateOpened { nameplate, .. })] => *nameplate,
            deliveries => panic!("opening a nameplate delivered {deliveries:?}"),
        }
    }

    #[test]
    fn opening_gives_a_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);

        // Exercise
        let deliveries =
            test_relay_server.request("desktopApp", &ClientMessage::OpenNameplate { request_id: RequestId(1) }, 1_000);

        // Verify
        assert!(matches!(&deliveries[..], [(_, ServerMessage::NameplateOpened { request_id: RequestId(1), .. })]));
    }

    #[test]
    fn opening_another_nameplate_closes_the_one_the_connection_opened() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "supportApp",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let deliveries =
            test_relay_server.request("desktopApp", &ClientMessage::OpenNameplate { request_id: RequestId(2) }, 1_000);

        // Verify
        assert_eq!(
            deliveries.first(),
            Some(&("supportApp".to_owned(), ServerMessage::NameplateClosed { request_id: None, nameplate }))
        );
    }

    #[test]
    fn opening_with_every_nameplate_open_answers_no_nameplate() {
        // Setup SUT
        let test_relay_server =
            TestRelayServer::with_nameplate_draws((0..Nameplate::COUNT).chain([0, 250, 500, 750, 999]));
        test_relay_server.connect("desktopApp", 1_000);
        for index in 0..Nameplate::COUNT {
            let connection = format!("opener{index}");
            test_relay_server.connect(&connection, 1_000);
            open(&test_relay_server, &connection, 1_000);
        }

        // Exercise
        let deliveries =
            test_relay_server.request("desktopApp", &ClientMessage::OpenNameplate { request_id: RequestId(1) }, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("desktopApp".to_owned(), ServerMessage::NoNameplate { request_id: RequestId(1) })]
        );
    }

    #[test]
    fn opening_draws_again_when_the_drawn_nameplate_is_open() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7, 7, 8]);
        test_relay_server.connect("otherDesktopApp", 1_000);
        test_relay_server.connect("desktopApp", 1_000);
        open(&test_relay_server, "otherDesktopApp", 1_000);

        // Exercise
        let deliveries =
            test_relay_server.request("desktopApp", &ClientMessage::OpenNameplate { request_id: RequestId(1) }, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![(
                "desktopApp".to_owned(),
                ServerMessage::NameplateOpened { request_id: RequestId(1), nameplate: Nameplate::new(8).unwrap() }
            )]
        );
    }

    #[test]
    fn opening_answers_no_nameplate_after_5_draws_of_open_nameplates_though_others_are_free() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([1, 2, 3, 4, 5, 1, 2, 3, 4, 5]);
        test_relay_server.connect("desktopApp", 1_000);
        for index in 1..=5 {
            let connection = format!("opener{index}");
            test_relay_server.connect(&connection, 1_000);
            open(&test_relay_server, &connection, 1_000);
        }

        // Exercise
        let deliveries =
            test_relay_server.request("desktopApp", &ClientMessage::OpenNameplate { request_id: RequestId(1) }, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("desktopApp".to_owned(), ServerMessage::NoNameplate { request_id: RequestId(1) })]
        );
    }

    #[test]
    fn opening_takes_the_fifth_draw_when_the_first_four_are_open() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([1, 2, 3, 4, 1, 2, 3, 4, 5]);
        test_relay_server.connect("desktopApp", 1_000);
        for index in 1..=4 {
            let connection = format!("opener{index}");
            test_relay_server.connect(&connection, 1_000);
            open(&test_relay_server, &connection, 1_000);
        }

        // Exercise
        let deliveries =
            test_relay_server.request("desktopApp", &ClientMessage::OpenNameplate { request_id: RequestId(1) }, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![(
                "desktopApp".to_owned(),
                ServerMessage::NameplateOpened { request_id: RequestId(1), nameplate: Nameplate::new(5).unwrap() }
            )]
        );
    }

    #[test]
    fn a_nameplate_opened_again_after_expiring_can_be_joined_though_its_previous_joiner_never_left() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7, 7]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        test_relay_server.connect("otherDesktopApp", 1_000);
        test_relay_server.connect("otherSupportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, 1_000);
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        open(&test_relay_server, "otherDesktopApp", ten_minutes_later);

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("otherSupportApp", &join, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![("otherSupportApp".to_owned(), ServerMessage::NameplateJoined { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn a_nameplate_opened_again_after_expiring_does_not_give_its_joiner_the_previous_waiting_payload() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7, 7]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("otherDesktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let send = ClientMessage::SendNameplate { request_id: RequestId(1), nameplate, payload: "start".to_owned() };
        test_relay_server.request("desktopApp", &send, 1_000);
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        open(&test_relay_server, "otherDesktopApp", ten_minutes_later);

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("supportApp", &join, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::NameplateJoined { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn opening_again_leaves_open_the_expired_nameplate_that_another_connection_opened_since() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7, 7, 8]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("otherDesktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        open(&test_relay_server, "otherDesktopApp", ten_minutes_later);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, ten_minutes_later);
        let open_again = ClientMessage::OpenNameplate { request_id: RequestId(2) };
        test_relay_server.request("desktopApp", &open_again, ten_minutes_later);

        // Exercise
        let send = ClientMessage::SendNameplate { request_id: RequestId(3), nameplate, payload: "start".to_owned() };
        let deliveries = test_relay_server.request("otherDesktopApp", &send, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![
                ("supportApp".to_owned(), ServerMessage::NameplatePayload { nameplate, payload: "start".to_owned() }),
                ("otherDesktopApp".to_owned(), ServerMessage::NameplateSent { request_id: RequestId(3) }),
            ]
        );
    }

    #[test]
    fn opening_again_the_same_expired_nameplate_keeps_it_open() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7, 7]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        open(&test_relay_server, "desktopApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", ten_minutes_later);

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        let deliveries = test_relay_server.request("supportApp", &join, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::NameplateJoined { request_id: RequestId(1) })]
        );
    }

    #[test]
    fn a_nameplate_opened_by_a_connection_that_ended_meanwhile_cannot_be_joined() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        test_relay_server.end_while_recording_a_nameplate("desktopApp");
        test_relay_server.request("desktopApp", &ClientMessage::OpenNameplate { request_id: RequestId(1) }, 1_000);

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(2), nameplate: Nameplate::new(7).unwrap() };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn a_nameplate_is_free_again_after_10_minutes() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws((0..Nameplate::COUNT).chain([7]));
        test_relay_server.connect("desktopApp", 1_000);
        for index in 0..Nameplate::COUNT {
            let connection = format!("opener{index}");
            test_relay_server.connect(&connection, 1_000);
            open(&test_relay_server, &connection, 1_000);
        }

        // Exercise
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        let deliveries = test_relay_server.request(
            "desktopApp",
            &ClientMessage::OpenNameplate { request_id: RequestId(1) },
            ten_minutes_later,
        );

        // Verify
        assert!(matches!(&deliveries[..], [(_, ServerMessage::NameplateOpened { request_id: RequestId(1), .. })]));
    }

    #[test]
    fn joining_a_nameplate_that_nobody_opened_answers_unknown_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("supportApp", 1_000);

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate: Nameplate::new(7).unwrap() };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(1) })]
        );
    }

    #[test]
    fn a_second_connection_cannot_join_a_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        test_relay_server.connect("intruder", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "supportApp",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("intruder", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("intruder".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn the_opener_cannot_join_its_own_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        let deliveries = test_relay_server.request("desktopApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("desktopApp".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(1) })]
        );
    }

    #[test]
    fn a_payload_sent_before_joining_reaches_the_joiner_after_its_answer() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let send = ClientMessage::SendNameplate { request_id: RequestId(1), nameplate, payload: "start".to_owned() };
        test_relay_server.request("desktopApp", &send, 1_000);

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![
                ("supportApp".to_owned(), ServerMessage::NameplateJoined { request_id: RequestId(2) }),
                ("supportApp".to_owned(), ServerMessage::NameplatePayload { nameplate, payload: "start".to_owned() }),
            ]
        );
    }

    #[test]
    fn a_second_payload_sent_before_joining_is_rate_limited() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let send = ClientMessage::SendNameplate { request_id: RequestId(1), nameplate, payload: "start".to_owned() };
        test_relay_server.request("desktopApp", &send, 1_000);

        // Exercise
        let send = ClientMessage::SendNameplate { request_id: RequestId(2), nameplate, payload: "again".to_owned() };
        let deliveries = test_relay_server.request("desktopApp", &send, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("desktopApp".to_owned(), ServerMessage::RateLimited { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn a_payload_over_4_kib_sent_before_joining_is_too_large() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);

        // Exercise
        let payload = "x".repeat(4 * 1024 + 1);
        let deliveries = test_relay_server.request(
            "desktopApp",
            &ClientMessage::SendNameplate { request_id: RequestId(1), nameplate, payload },
            1_000,
        );

        // Verify
        assert_eq!(deliveries, vec![("desktopApp".to_owned(), ServerMessage::TooLarge { request_id: RequestId(1) })]);
    }

    #[test]
    fn a_payload_over_4_kib_reaches_a_connection_that_joined() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, 1_000);

        // Exercise
        let payload = "x".repeat(4 * 1024 + 1);
        let deliveries = test_relay_server.request(
            "desktopApp",
            &ClientMessage::SendNameplate { request_id: RequestId(1), nameplate, payload: payload.clone() },
            1_000,
        );

        // Verify
        assert_eq!(
            deliveries,
            vec![
                ("supportApp".to_owned(), ServerMessage::NameplatePayload { nameplate, payload }),
                ("desktopApp".to_owned(), ServerMessage::NameplateSent { request_id: RequestId(1) }),
            ]
        );
    }

    #[test]
    fn a_payload_reaches_the_other_connection_of_the_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "supportApp",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let send = ClientMessage::SendNameplate { request_id: RequestId(2), nameplate, payload: "share".to_owned() };
        let deliveries = test_relay_server.request("supportApp", &send, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![
                ("desktopApp".to_owned(), ServerMessage::NameplatePayload { nameplate, payload: "share".to_owned() }),
                ("supportApp".to_owned(), ServerMessage::NameplateSent { request_id: RequestId(2) }),
            ]
        );
    }

    #[test]
    fn sending_to_a_nameplate_of_other_connections_answers_unknown_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("intruder", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);

        // Exercise
        let send = ClientMessage::SendNameplate { request_id: RequestId(1), nameplate, payload: "share".to_owned() };
        let deliveries = test_relay_server.request("intruder", &send, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("intruder".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(1) })]
        );
    }

    #[test]
    fn a_payload_over_16_kib_is_too_large() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, 1_000);

        // Exercise
        let payload = "x".repeat(16 * 1024 + 1);
        let deliveries = test_relay_server.request(
            "desktopApp",
            &ClientMessage::SendNameplate { request_id: RequestId(1), nameplate, payload },
            1_000,
        );

        // Verify
        assert_eq!(deliveries, vec![("desktopApp".to_owned(), ServerMessage::TooLarge { request_id: RequestId(1) })]);
    }

    #[test]
    fn closing_a_nameplate_tells_the_other_connection() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "supportApp",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let close = ClientMessage::CloseNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("desktopApp", &close, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![
                ("supportApp".to_owned(), ServerMessage::NameplateClosed { request_id: None, nameplate }),
                ("desktopApp".to_owned(), ServerMessage::NameplateClosed { request_id: Some(RequestId(2)), nameplate }),
            ]
        );
    }

    #[test]
    fn a_closed_nameplate_can_no_longer_be_joined() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "desktopApp",
            &ClientMessage::CloseNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn closing_a_nameplate_of_other_connections_leaves_it_open() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("intruder", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "intruder",
            &ClientMessage::CloseNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::NameplateJoined { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn leaving_closes_the_nameplate_for_the_other_connection() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "supportApp",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let deliveries = test_relay_server.disconnect("supportApp", 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("desktopApp".to_owned(), ServerMessage::NameplateClosed { request_id: None, nameplate })]
        );
    }

    #[test]
    fn leaving_closes_the_nameplate_for_the_connection_that_joined() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.request(
            "supportApp",
            &ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate },
            1_000,
        );

        // Exercise
        let deliveries = test_relay_server.disconnect("desktopApp", 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::NameplateClosed { request_id: None, nameplate })]
        );
    }

    #[test]
    fn leaving_closes_every_nameplate_that_the_connection_joined() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([1, 2]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("otherDesktopApp", 1_000);
        test_relay_server.connect("intruder", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let other_nameplate = open(&test_relay_server, "otherDesktopApp", 1_000);
        for (request_id, joined_nameplate) in [(1, nameplate), (2, other_nameplate)] {
            let join = ClientMessage::JoinNameplate { request_id: RequestId(request_id), nameplate: joined_nameplate };
            test_relay_server.request("intruder", &join, 1_000);
        }

        // Exercise
        let mut deliveries = test_relay_server.disconnect("intruder", 1_000);

        // Verify
        deliveries.sort_by(|first, second| first.0.cmp(&second.0));
        assert_eq!(
            deliveries,
            vec![
                ("desktopApp".to_owned(), ServerMessage::NameplateClosed { request_id: None, nameplate }),
                (
                    "otherDesktopApp".to_owned(),
                    ServerMessage::NameplateClosed { request_id: None, nameplate: other_nameplate }
                ),
            ]
        );
    }

    #[test]
    fn leaving_leaves_open_the_expired_nameplate_that_another_connection_opened_since() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7, 7]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("otherDesktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        open(&test_relay_server, "otherDesktopApp", ten_minutes_later);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, ten_minutes_later);
        test_relay_server.disconnect("desktopApp", ten_minutes_later);

        // Exercise
        let send = ClientMessage::SendNameplate { request_id: RequestId(2), nameplate, payload: "start".to_owned() };
        let deliveries = test_relay_server.request("otherDesktopApp", &send, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![
                ("supportApp".to_owned(), ServerMessage::NameplatePayload { nameplate, payload: "start".to_owned() }),
                ("otherDesktopApp".to_owned(), ServerMessage::NameplateSent { request_id: RequestId(2) }),
            ]
        );
    }

    #[test]
    fn leaving_leaves_open_a_nameplate_that_the_connection_joined_before_another_connection_opened_it() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws([7, 7]);
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        test_relay_server.connect("otherDesktopApp", 1_000);
        test_relay_server.connect("otherSupportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, 1_000);
        let close = ClientMessage::CloseNameplate { request_id: RequestId(2), nameplate };
        test_relay_server.request("desktopApp", &close, 1_000);
        open(&test_relay_server, "otherDesktopApp", 1_000);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(3), nameplate };
        test_relay_server.request("otherSupportApp", &join, 1_000);
        test_relay_server.disconnect("supportApp", 1_000);

        // Exercise
        let send = ClientMessage::SendNameplate { request_id: RequestId(4), nameplate, payload: "start".to_owned() };
        let deliveries = test_relay_server.request("otherDesktopApp", &send, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![
                (
                    "otherSupportApp".to_owned(),
                    ServerMessage::NameplatePayload { nameplate, payload: "start".to_owned() }
                ),
                ("otherDesktopApp".to_owned(), ServerMessage::NameplateSent { request_id: RequestId(4) }),
            ]
        );
    }

    #[test]
    fn a_connection_that_ended_while_joining_closes_the_nameplate_for_its_opener() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        test_relay_server.end_while_recording_a_nameplate("supportApp");

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("desktopApp".to_owned(), ServerMessage::NameplateClosed { request_id: None, nameplate })]
        );
    }

    #[test]
    fn joining_an_expired_nameplate_answers_unknown_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);

        // Exercise
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        let deliveries = test_relay_server.request("supportApp", &join, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(1) })]
        );
    }

    #[test]
    fn sending_to_an_expired_nameplate_answers_unknown_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, 1_000);

        // Exercise
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        let send = ClientMessage::SendNameplate { request_id: RequestId(2), nameplate, payload: "share".to_owned() };
        let deliveries = test_relay_server.request("desktopApp", &send, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![("desktopApp".to_owned(), ServerMessage::UnknownNameplate { request_id: RequestId(2) })]
        );
    }

    #[test]
    fn closing_an_expired_nameplate_tells_nobody() {
        // Setup SUT
        let test_relay_server = TestRelayServer::new();
        test_relay_server.connect("desktopApp", 1_000);
        test_relay_server.connect("supportApp", 1_000);
        let nameplate = open(&test_relay_server, "desktopApp", 1_000);
        let join = ClientMessage::JoinNameplate { request_id: RequestId(1), nameplate };
        test_relay_server.request("supportApp", &join, 1_000);

        // Exercise
        let ten_minutes_later = 1_000 + 10 * 60 * 1000;
        let close = ClientMessage::CloseNameplate { request_id: RequestId(2), nameplate };
        let deliveries = test_relay_server.request("desktopApp", &close, ten_minutes_later);

        // Verify
        assert_eq!(
            deliveries,
            vec![(
                "desktopApp".to_owned(),
                ServerMessage::NameplateClosed { request_id: Some(RequestId(2)), nameplate }
            )]
        );
    }

    #[test]
    fn a_connection_joins_its_16th_nameplate() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws(1..=16);
        test_relay_server.connect("supportApp", 1_000);
        let mut nameplates = Vec::new();
        for index in 1..=16 {
            let connection = format!("desktopApp{index}");
            test_relay_server.connect(&connection, 1_000);
            nameplates.push(open(&test_relay_server, &connection, 1_000));
        }
        for (request_id, nameplate) in (1..=15).zip(&nameplates) {
            let join = ClientMessage::JoinNameplate { request_id: RequestId(request_id), nameplate: *nameplate };
            test_relay_server.request("supportApp", &join, 1_000);
        }

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(16), nameplate: nameplates[15] };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::NameplateJoined { request_id: RequestId(16) })]
        );
    }

    #[test]
    fn joining_a_17th_nameplate_is_rate_limited() {
        // Setup SUT
        let test_relay_server = TestRelayServer::with_nameplate_draws(1..=17);
        test_relay_server.connect("supportApp", 1_000);
        let mut nameplates = Vec::new();
        for index in 1..=17 {
            let connection = format!("desktopApp{index}");
            test_relay_server.connect(&connection, 1_000);
            nameplates.push(open(&test_relay_server, &connection, 1_000));
        }
        for (request_id, nameplate) in (1..=16).zip(&nameplates) {
            let join = ClientMessage::JoinNameplate { request_id: RequestId(request_id), nameplate: *nameplate };
            test_relay_server.request("supportApp", &join, 1_000);
        }

        // Exercise
        let join = ClientMessage::JoinNameplate { request_id: RequestId(17), nameplate: nameplates[16] };
        let deliveries = test_relay_server.request("supportApp", &join, 1_000);

        // Verify
        assert_eq!(
            deliveries,
            vec![("supportApp".to_owned(), ServerMessage::RateLimited { request_id: RequestId(17) })]
        );
    }
}
