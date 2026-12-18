//! A fake of Cyrano's server, for the smoke test of the installed desktop app
//! (`scripts/deb-tests.sh` and `scripts/macos-app-tests.sh`):
//! `cyrano-fake-server <address>` listens on `address`, such as
//! `127.0.0.1:8787`, for the desktop app, built with the feature
//! `development-server-urls`, that both `CYRANO_API_BASE_URL` and
//! `CYRANO_AUTH_BASE_URL` point at it.
//!
//! It finds the route of each request by its method and path and gives a
//! fixed answer: a token for the stored account's refresh token, an account
//! with the beta plan, a transcription stream on its own `ws://` URL, where
//! it plays OpenAI's Realtime API and hears a fixed request, a model's answer
//! of a click step in the middle of the screen and then done, a speech stream
//! on the same URL, where it reads any text as a moment of silence, and no
//! content for a stream's usage or the end of a conversation. It checks the
//! access token and parses every request into the protocol's types, as the
//! server does. It prints one line for each request, with the status of its
//! answer, and one for each session of the Realtime API, which the smoke test
//! reads.

mod accept_realtime_socket;
mod fake_answer;
mod fake_guidance;
mod fake_speech_session;
mod fake_transcription_session;
mod http_request;

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;
use std::thread;

use cyrano_cloud_protocol::ErrorCode;

use crate::fake_answer::{CLIENT_SECRET, FakeAnswer};
use crate::fake_speech_session::fake_speech_session;
use crate::fake_transcription_session::fake_transcription_session;
use crate::http_request::HttpRequest;

/// Where the fake plays the WebSocket of OpenAI's Realtime API.
const REALTIME_PATH: &str = "/realtime";

fn main() -> ExitCode {
    let Some(address) = std::env::args().nth(1) else {
        eprintln!("usage: cyrano-fake-server <address>, such as 127.0.0.1:8787");
        return ExitCode::FAILURE;
    };
    let listener = match TcpListener::bind(&address) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("cyrano-fake-server: {address}: {error}");
            return ExitCode::FAILURE;
        }
    };
    println!("cyrano-fake-server: listening on http://{address}");
    let realtime_url = format!("ws://{address}{REALTIME_PATH}");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let realtime_url = realtime_url.clone();
                thread::spawn(move || answer(stream, &realtime_url));
            }
            Err(error) => eprintln!("cyrano-fake-server: a connection failed: {error}"),
        }
    }
    ExitCode::SUCCESS
}

/// Answers the one request of the connection, and closes it. A request for
/// [`REALTIME_PATH`] opens a session of the Realtime API instead: a
/// transcription session when its query string says so, as the desktop app's
/// does, else a session that reads a text aloud.
fn answer(mut stream: TcpStream, realtime_url: &str) {
    let (request_line, fake_answer) = match HttpRequest::read(&mut stream) {
        Ok(http_request)
            if http_request.method == "GET" && http_request.path.split('?').next() == Some(REALTIME_PATH) =>
        {
            if http_request.path.ends_with("?intent=transcription") {
                match fake_transcription_session(stream, &http_request, CLIENT_SECRET) {
                    Ok(appends) => println!("Realtime: heard {appends} appends of audio, then the commit"),
                    Err(error) => println!("Realtime: refused the session: {error}"),
                }
            } else {
                match fake_speech_session(stream, &http_request, CLIENT_SECRET) {
                    Ok(text) => println!("Realtime: read {} characters aloud", text.chars().count()),
                    Err(error) => println!("Realtime: refused the session: {error}"),
                }
            }
            return;
        }
        Ok(http_request) => {
            (format!("{} {}", http_request.method, http_request.path), FakeAnswer::to(&http_request, realtime_url))
        }
        Err(error) => (format!("an unreadable request ({error})"), FakeAnswer::error(ErrorCode::InvalidRequest)),
    };
    println!("{request_line} {}", fake_answer.status);
    let response = format!(
        "HTTP/1.1 {} Fake\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        fake_answer.status,
        fake_answer.body.len(),
        fake_answer.body
    );
    if let Err(error) = stream.write_all(response.as_bytes()) {
        eprintln!("cyrano-fake-server: answering {request_line}: {error}");
    }
}
