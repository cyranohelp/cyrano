use std::collections::HashMap;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures_lite::StreamExt;
use zbus::{Connection, DynamicType, OwnedVariant, Variant};

use crate::ScreenCastFailure;

/// The desktop portal's bus name and object, on the session bus.
pub(crate) const DESKTOP_PORTAL: (&str, &str) = ("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop");
const SCREEN_CAST_INTERFACE: &str = "org.freedesktop.portal.ScreenCast";
const REQUEST_INTERFACE: &str = "org.freedesktop.portal.Request";

/// How long the portal may take over a call, or over a request that shows
/// nothing: the session bus may first have to start it. Every call has a
/// bound of its own: zbus waits forever, and the portal's own calls may sit
/// on GLib's 25 s.
///
/// xdg-desktop-portal 1.21.1 may stop answering anything for 25 s after a
/// screen cast's `OpenPipeWireRemote`, which a capture calls: a look then
/// fails on this bound, and the looks after the 25 s work again. In the
/// portal's own process, PipeWire's realtime module asks the portal's
/// Realtime interface for realtime scheduling with a blocking call, which
/// only the portal's main thread answers; when a thread of the portal ends
/// one of its PipeWire connections while that call waits, holding a lock
/// that the main thread waits for, the three wait on each other until
/// libdbus gives the call up. Seen with PipeWire 1.6.2 on Ubuntu 26.04
/// (GNOME 50), in the harness's tests of the screen capturer, from the
/// portal's stacks while it was silent; the harness avoids it, users cannot.
pub(crate) const CALL_TIMEOUT: Duration = Duration::from_secs(10);

/// The response that means success: 1 is the user's cancel, 2 anything else.
const SUCCESS_RESPONSE: u32 = 0;
const CANCELLED_RESPONSE: u32 = 1;

/// Numbers the handle tokens of this process, which name its requests and
/// sessions: the desktop portal makes their object paths of them.
static HANDLE_TOKEN_NUMBER: AtomicU64 = AtomicU64::new(0);

/// A new handle token, unique on this process's connections.
pub(crate) fn handle_token() -> String {
    format!("cyrano_{}_{}", process::id(), HANDLE_TOKEN_NUMBER.fetch_add(1, Ordering::Relaxed))
}

/// Calls `method` of the screen cast portal, with the body that `body` makes
/// of the handle token that the call's options must carry, and waits at most
/// `timeout` for the portal's response, which comes as a signal of a request
/// object of its own: its results, on success.
///
/// The response may wait for the user, who answers the portal's dialog: past
/// `timeout`, the request is closed, which closes its dialog. The user's
/// cancel is told apart from every other failure.
pub(crate) fn portal_request<B>(
    connection: &Connection,
    method: &str,
    body: impl FnOnce(String) -> B,
    timeout: Duration,
) -> Result<HashMap<String, OwnedVariant>, ScreenCastFailure>
where
    B: zbus::export::serde::Serialize + DynamicType,
{
    let token = handle_token();
    // The desktop portal names the request after this connection's unique
    // name, `:1.42` as `1_42`, and the token.
    let unique_name = connection.unique_name().ok_or("the session bus gave no unique name")?;
    let sender = unique_name.trim_start_matches(':').replace('.', "_");
    let request_path = format!("{}/request/{sender}/{token}", DESKTOP_PORTAL.1);
    let describe = |error: zbus::Error| format!("the screen cast portal's {method}: {error}");
    zbus::block_on(async {
        // Without caching its properties, which a request has none of: a
        // proxy would otherwise ask for them all.
        let request: zbus::Proxy = zbus::proxy::Builder::new(connection)
            .destination(DESKTOP_PORTAL.0)
            .path(request_path.as_str())
            .interface(REQUEST_INTERFACE)
            .cache_properties(zbus::proxy::CacheProperties::No)
            .build()
            .await
            .map_err(describe)?;
        // Before the call, so that no response comes before the wait for it:
        // the subscription is a call to the bus.
        let mut responses = within(CALL_TIMEOUT, request.receive_signal("Response"))
            .await
            .ok_or_else(|| {
                format!(
                    "the session bus did not subscribe to the portal's response within {} s",
                    CALL_TIMEOUT.as_secs()
                )
            })?
            .map_err(describe)?;
        within(
            CALL_TIMEOUT,
            connection.call_method(
                Some(DESKTOP_PORTAL.0),
                DESKTOP_PORTAL.1,
                Some(SCREEN_CAST_INTERFACE),
                method,
                &body(token.clone()),
            ),
        )
        .await
        .ok_or_else(|| format!("the screen cast portal did not take {method} within {} s", CALL_TIMEOUT.as_secs()))?
        .map_err(describe)?;
        let timed_out = async {
            async_io::Timer::after(timeout).await;
            None
        };
        let Some(response) = futures_lite::future::or(responses.next(), timed_out).await else {
            // Closing ends the dialog, if one shows; the portal then sends no
            // response.
            let _ = within(CALL_TIMEOUT, request.call_method("Close", &())).await;
            return Err(ScreenCastFailure::Failed(format!(
                "the screen cast portal did not answer {method} within {} s",
                timeout.as_secs()
            )));
        };
        let (response_code, results): (u32, HashMap<String, OwnedVariant>) =
            response.body().deserialize().map_err(describe)?;
        match response_code {
            SUCCESS_RESPONSE => Ok(results),
            CANCELLED_RESPONSE => Err(ScreenCastFailure::NotShared),
            _ => Err(ScreenCastFailure::Failed(format!("the screen cast portal failed {method}"))),
        }
    })
}

/// Calls `method` of `interface` at `path` of `destination`, and waits at
/// most `timeout` for its reply.
pub(crate) fn bounded_call<B>(
    connection: &Connection,
    (destination, path, interface): (&str, &str, &str),
    method: &str,
    body: &B,
    timeout: Duration,
) -> Result<zbus::Message, String>
where
    B: zbus::export::serde::Serialize + DynamicType,
{
    zbus::block_on(within(timeout, connection.call_method(Some(destination), path, Some(interface), method, body)))
        .ok_or_else(|| format!("{destination} did not answer {method} within {} s", timeout.as_secs()))?
        .map_err(|error| format!("{destination}'s {method}: {error}"))
}

/// The output of `future`, or none if it takes longer than `timeout`.
async fn within<T>(timeout: Duration, future: impl Future<Output = T>) -> Option<T> {
    let timed_out = async {
        async_io::Timer::after(timeout).await;
        None
    };
    futures_lite::future::or(async { Some(future.await) }, timed_out).await
}

/// The options of a call, which the portal reads as a dictionary of variants.
pub(crate) type PortalOptions<'a> = HashMap<&'a str, Variant<'a>>;
