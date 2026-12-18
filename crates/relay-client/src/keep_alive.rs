use std::time::Duration;

/// When a connection pings the relay server, and how long it waits for the
/// pong: a connection whose server does not answer is dead, as one that
/// went half-open while the computer slept or changed network, and ends so
/// that its owner connects again.
#[derive(Clone, Copy, Debug)]
pub(crate) struct KeepAlive {
    /// How long a connection that sends nothing waits before it pings.
    pub(crate) ping_interval: Duration,
    /// How long it waits for the pong before it ends.
    pub(crate) pong_timeout: Duration,
}

impl KeepAlive {
    /// A ping well within API Gateway's 10 minutes, after which it closes an
    /// idle connection, and the wait of a request for its answer.
    pub(crate) const RELAY_SERVER: KeepAlive =
        KeepAlive { ping_interval: Duration::from_secs(4 * 60), pong_timeout: Duration::from_secs(15) };
}
