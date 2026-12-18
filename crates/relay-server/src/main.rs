//! The local relay server, for development: `cyrano-relay-server [--host
//! <address>] [--port <port>]` listens on the host (127.0.0.1 by default)
//! and the port (8787), and keeps everything in memory. `mise run relay-server:dev`
//! runs it, and the desktop app reaches it with
//! `CYRANO_RELAY_URL=ws://localhost:8787`.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::process::ExitCode;
use std::thread;

use cyrano_relay_server::LocalRelayServer;

const USAGE: &str = "usage: cyrano-relay-server [--host <address>] [--port <port>]";
const DEFAULT_PORT: u16 = 8787;

fn main() -> ExitCode {
    let mut host = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let mut port = DEFAULT_PORT;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let value = arguments.next();
        let parsed = match (argument.as_str(), value) {
            ("--host", Some(value)) => value.parse().map(|value| host = value).is_ok(),
            ("--port", Some(value)) => value.parse().map(|value| port = value).is_ok(),
            _ => false,
        };
        if !parsed {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    }
    match LocalRelayServer::start(SocketAddr::new(host, port)) {
        Ok(local_relay_server) => {
            println!("cyrano-relay-server: listening on {}", local_relay_server.url());
            loop {
                thread::park();
            }
        }
        Err(error) => {
            eprintln!("cyrano-relay-server: {error}");
            ExitCode::FAILURE
        }
    }
}
