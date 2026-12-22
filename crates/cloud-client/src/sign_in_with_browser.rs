use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use cyrano_cloud_protocol::Language;

use crate::CloudError;
use crate::authorization_code::AuthorizationCode;
use crate::callback_request::{CALLBACK_PATH, CallbackRequest};
use crate::percent_encoding::percent_encode;
use crate::pkce::Pkce;
use crate::sign_in_page_text::SignInPageText;

/// The loopback ports that the sign-in service accepts in a redirect URI. A
/// sign-in listens on the first free one, so that another sign-in still
/// waiting, or another program, leaves it two more.
const LOOPBACK_PORTS: [u16; 3] = [47831, 47832, 47833];
/// How long a sign-in waits for the user to finish it in the browser.
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const ACCEPT_INTERVAL: Duration = Duration::from_millis(100);
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// More than a browser's request head needs.
const MAXIMUM_REQUEST_HEAD: usize = 16 * 1024;

/// Opens the sign-in pages in the system browser, with PKCE, and waits for
/// them to send the browser back to the desktop app with an authorization code.
/// It fails as soon as `replaced` says that a newer sign-in has started.
pub(crate) fn sign_in_with_browser(
    auth_base_url: &str,
    client_id: &str,
    language: Language,
    replaced: &dyn Fn() -> bool,
) -> Result<AuthorizationCode, CloudError> {
    let (listener, port) = LOOPBACK_PORTS
        .into_iter()
        .find_map(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok().map(|listener| (listener, port)))
        .ok_or_else(|| CloudError::Other("every sign-in port is taken".to_string()))?;
    // The sign-in service knows the redirect URIs by the name localhost.
    let redirect_uri = format!("http://localhost:{port}{CALLBACK_PATH}");
    let pkce = Pkce::generate()?;
    let language_parameter = match language {
        Language::It => "&lang=it",
        Language::En => "&lang=en",
        Language::Es => "&lang=es",
        Language::Fr => "&lang=fr",
        Language::De => "&lang=de",
        // The sign-in pages have Brazilian Portuguese only, nearer than English.
        Language::Pt => "&lang=pt-BR",
        // The sign-in pages have no Lithuanian or Polish: they choose by the
        // browser.
        Language::Lt | Language::Pl => "",
    };
    let authorize_url = format!(
        "{auth_base_url}/oauth2/authorize?response_type=code&client_id={}&redirect_uri={}\
         &scope=openid%20email%20profile&state={}&code_challenge={}&code_challenge_method=S256{language_parameter}",
        percent_encode(client_id),
        percent_encode(&redirect_uri),
        percent_encode(&pkce.state),
        percent_encode(&pkce.code_challenge()),
    );
    open_browser(&authorize_url)?;
    let code = wait_for_callback(&listener, &pkce.state, language, SIGN_IN_TIMEOUT, replaced)?;
    Ok(AuthorizationCode { code, redirect_uri, code_verifier: pkce.code_verifier })
}

#[cfg(target_os = "macos")]
const BROWSER_OPENER: &str = "open";
#[cfg(target_os = "linux")]
const BROWSER_OPENER: &str = "xdg-open";

#[cfg(not(windows))]
fn open_browser(url: &str) -> Result<(), CloudError> {
    let status = std::process::Command::new(BROWSER_OPENER)
        .arg(url)
        .status()
        .map_err(|error| CloudError::Other(format!("{BROWSER_OPENER} cannot open the browser: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(CloudError::Other(format!("{BROWSER_OPENER} cannot open the browser: {status}")))
    }
}

/// Windows opens a URL in the default browser through its shell, as a click
/// on a link does: `cmd`'s `start`, the command line's way, would cut the
/// URL at its first `&`.
#[cfg(windows)]
fn open_browser(url: &str) -> Result<(), CloudError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |text: &str| OsStr::new(text).encode_wide().chain([0]).collect::<Vec<u16>>();
    let (operation, file) = (wide("open"), wide(url));
    // SAFETY: two NUL-terminated UTF-16 strings that outlive the call, and no
    // owner window, parameters or directory.
    let instance = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Not a handle: a code, which is greater than 32 when the shell opened
    // the URL.
    let code = instance as isize;
    if code > 32 { Ok(()) } else { Err(CloudError::Other(format!("Windows cannot open the browser: error {code}"))) }
}

/// Answers the browser's requests until one brings the code, or the refusal,
/// of the sign-in whose state is `state`, and gives that code. A code or an
/// error with another state belongs to no sign-in of this listener: any web
/// page open in the browser can send one to its fixed port, so it is answered
/// as failed and the wait goes on, lest such a page end the user's sign-in.
/// It stops waiting at the timeout, or once `replaced` says that a newer
/// sign-in has started.
fn wait_for_callback(
    listener: &TcpListener,
    state: &str,
    language: Language,
    timeout: Duration,
    replaced: &dyn Fn() -> bool,
) -> Result<String, CloudError> {
    let describe = |error: std::io::Error| CloudError::Other(format!("the sign-in listener: {error}"));
    // Not blocking, so that the wait can end at the deadline, or when a newer
    // sign-in replaces this one.
    listener.set_nonblocking(true).map_err(describe)?;
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if replaced() {
            return Err(CloudError::Other("a newer sign-in replaced this one".to_string()));
        }
        let mut stream = match listener.accept() {
            Ok((stream, _address)) => stream,
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(ACCEPT_INTERVAL);
                continue;
            }
            Err(error) => return Err(describe(error)),
        };
        let callback_request = CallbackRequest::parse(&read_request_head(&mut stream));
        let page_text = SignInPageText::of(language);
        match callback_request {
            CallbackRequest::Unrelated => respond(&mut stream, "404 Not Found", ""),
            CallbackRequest::Code { code, state: callback_state } if callback_state == state => {
                respond(&mut stream, "200 OK", &page_text.page(language, true));
                return Ok(code);
            }
            CallbackRequest::Refused { error, state: callback_state } if callback_state == state => {
                respond(&mut stream, "200 OK", &page_text.page(language, false));
                return Err(CloudError::Other(format!("the sign-in was refused: {error}")));
            }
            CallbackRequest::Code { .. } | CallbackRequest::Refused { .. } => {
                respond(&mut stream, "400 Bad Request", &page_text.page(language, false));
            }
        }
    }
    Err(CloudError::Other("the sign-in was not finished in time".to_string()))
}

/// The request's head, or as much of it as arrives in time.
fn read_request_head(stream: &mut TcpStream) -> String {
    // The listener does not block, and on some systems its streams inherit
    // that.
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let mut request_head = Vec::new();
    let mut buffer = [0; 1024];
    while !request_head.windows(4).any(|window| window == b"\r\n\r\n") && request_head.len() < MAXIMUM_REQUEST_HEAD {
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => request_head.extend_from_slice(&buffer[..read]),
        }
    }
    String::from_utf8_lossy(&request_head).into_owned()
}

fn respond(stream: &mut TcpStream, status: &str, html: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
        html.len()
    );
    // The browser may have gone; the sign-in's outcome stands anyway.
    let _ = stream.write_all(response.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_callback_of_this_sign_in_gives_its_code() {
        // Setup SUT
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        // Exercise
        let browser =
            thread::spawn(move || request_page(port, b"GET /callback?code=the-code&state=the-state HTTP/1.1\r\n\r\n"));
        let code = wait_for_callback(&listener, "the-state", Language::En, Duration::from_secs(5), &|| false);

        // Verify
        assert_eq!(code, Ok("the-code".to_string()));
        assert!(browser.join().unwrap().starts_with("HTTP/1.1 200 OK"));
    }

    #[test]
    fn a_callback_with_another_state_does_not_end_the_sign_in_and_the_right_one_still_signs_in() {
        // Setup SUT
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        // Exercise
        let browser = thread::spawn(move || {
            [
                b"GET /callback?code=forged-code&state=forged HTTP/1.1\r\n\r\n".as_slice(),
                b"GET /callback?code=the-code&state=the-state HTTP/1.1\r\n\r\n".as_slice(),
            ]
            .map(|request| request_page(port, request))
        });
        let code = wait_for_callback(&listener, "the-state", Language::En, Duration::from_secs(5), &|| false);

        // Verify
        assert_eq!(code, Ok("the-code".to_string()));
        let [forged_page, page] = browser.join().unwrap();
        assert!(forged_page.starts_with("HTTP/1.1 400 Bad Request"));
        assert!(page.starts_with("HTTP/1.1 200 OK"));
    }

    #[test]
    fn an_error_with_another_state_does_not_end_the_sign_in() {
        // Setup SUT
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        // Exercise
        thread::spawn(move || {
            request_page(port, b"GET /callback?error=access_denied&state=forged HTTP/1.1\r\n\r\n");
            request_page(port, b"GET /callback?code=the-code&state=the-state HTTP/1.1\r\n\r\n");
        });
        let code = wait_for_callback(&listener, "the-state", Language::En, Duration::from_secs(5), &|| false);

        // Verify
        assert_eq!(code, Ok("the-code".to_string()));
    }

    #[test]
    fn an_error_without_a_state_does_not_end_the_sign_in() {
        // Setup SUT
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        // Exercise
        thread::spawn(move || {
            request_page(port, b"GET /callback?error=access_denied HTTP/1.1\r\n\r\n");
            request_page(port, b"GET /callback?code=the-code&state=the-state HTTP/1.1\r\n\r\n");
        });
        let code = wait_for_callback(&listener, "the-state", Language::En, Duration::from_secs(5), &|| false);

        // Verify
        assert_eq!(code, Ok("the-code".to_string()));
    }

    #[test]
    fn an_error_with_the_state_of_this_sign_in_ends_it_as_refused() {
        // Setup SUT
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        // Exercise
        thread::spawn(move || {
            request_page(port, b"GET /callback?error=access_denied&state=the-state HTTP/1.1\r\n\r\n");
        });
        let code = wait_for_callback(&listener, "the-state", Language::En, Duration::from_secs(5), &|| false);

        // Verify
        assert_eq!(code, Err(CloudError::Other("the sign-in was refused: access_denied".to_string())));
    }

    #[test]
    fn a_sign_in_that_a_newer_one_replaced_stops_waiting_before_its_timeout() {
        // Setup SUT
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();

        // Exercise
        let started_at = Instant::now();
        let code = wait_for_callback(&listener, "the-state", Language::En, Duration::from_secs(60), &|| true);

        // Verify
        assert!(code.is_err());
        assert!(started_at.elapsed() < Duration::from_secs(5));
    }

    /// Sends `request` to the listener on `port`, as a browser would, and
    /// reads the whole answer, which the listener closes.
    fn request_page(port: u16, request: &[u8]) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        stream.write_all(request).unwrap();
        let mut page = String::new();
        let _ = stream.read_to_string(&mut page);
        page
    }
}
