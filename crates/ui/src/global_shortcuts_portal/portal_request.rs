use std::collections::HashMap;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures_lite::StreamExt;
use zbus::{Connection, DynamicType, OwnedVariant, Variant};

/// The desktop portal's bus name and object, on the session bus.
pub(crate) const DESKTOP_PORTAL: (&str, &str) = ("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop");
pub(crate) const GLOBAL_SHORTCUTS_INTERFACE: &str = "org.freedesktop.portal.GlobalShortcuts";
const REQUEST_INTERFACE: &str = "org.freedesktop.portal.Request";

/// How long the portal may take over a call, or over a request that shows
/// nothing: the session bus may first have to start it. Every call has a
/// bound of its own: zbus waits forever.
///
/// xdg-desktop-portal 1.21.1 may stop answering anything for 25 s after a
/// screen cast's `OpenPipeWireRemote`, as a look of the screen capturer
/// calls, by a deadlock of its own that the screen capturer's
/// `CALL_TIMEOUT` describes: a binding then fails on this bound, and is
/// tried again, and the shortcuts' activations, which the same portal
/// passes on, arrive up to 25 s late, a held shortcut being let go
/// meanwhile for want of repeats.
pub(crate) const CALL_TIMEOUT: Duration = Duration::from_secs(10);

/// The response that means success. GNOME answers 2, not 1, when the user
/// cancels its dialog, so the two are not told apart.
const SUCCESS_RESPONSE: u32 = 0;

/// Numbers the handle tokens of this process, which name its requests and
/// sessions: the desktop portal makes their object paths of them.
static HANDLE_TOKEN_NUMBER: AtomicU64 = AtomicU64::new(0);

/// A new handle token, unique on this process's connections.
pub(crate) fn handle_token() -> String {
    format!("cyrano_shortcuts_{}_{}", process::id(), HANDLE_TOKEN_NUMBER.fetch_add(1, Ordering::Relaxed))
}

/// Why a request of the global shortcuts portal failed: the portal answered
/// it, refusing it or reporting that the user cancelled its dialog, which
/// GNOME does not tell apart, or it never answered, as when it could not be
/// reached or took too long.
#[derive(Debug)]
pub(crate) enum PortalFailure {
    Answered(String),
    Unanswered(String),
}

impl std::fmt::Display for PortalFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PortalFailure::Answered(reason) | PortalFailure::Unanswered(reason) => formatter.write_str(reason),
        }
    }
}

/// Calls `method` of the global shortcuts portal, with the body that `body`
/// makes of the handle token that the call's options must carry, and waits
/// for the portal's response, which comes as a signal of a request object of
/// its own: its results, on success.
///
/// The response is waited for at most `response_timeout`, or, without one,
/// as long as the user takes to answer the desktop's dialog, as at
/// `BindShortcuts`'s first time: closing the request would not close GNOME's
/// dialog, whose answer the portal would then drop. A portal that crashes
/// meanwhile leaves that wait, and the shortcuts, waiting until the desktop
/// app starts again. The calls have their bound.
pub(crate) fn portal_request<B>(
    connection: &Connection,
    method: &str,
    body: impl FnOnce(String) -> B,
    response_timeout: Option<Duration>,
) -> Result<HashMap<String, OwnedVariant>, PortalFailure>
where
    B: zbus::export::serde::Serialize + DynamicType,
{
    let token = handle_token();
    // The desktop portal names the request after this connection's unique
    // name, `:1.42` as `1_42`, and the token.
    let unique_name = connection
        .unique_name()
        .ok_or_else(|| PortalFailure::Unanswered("the session bus gave no unique name".to_string()))?;
    let sender = unique_name.trim_start_matches(':').replace('.', "_");
    let request_path = format!("{}/request/{sender}/{token}", DESKTOP_PORTAL.1);
    let describe =
        |error: zbus::Error| PortalFailure::Unanswered(format!("the global shortcuts portal's {method}: {error}"));
    let unsubscribed = || {
        PortalFailure::Unanswered(format!(
            "the session bus did not subscribe to the portal's signals within {} s",
            CALL_TIMEOUT.as_secs()
        ))
    };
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
        // each subscription is a call to the bus.
        let mut responses = within(CALL_TIMEOUT, request.receive_signal("Response"))
            .await
            .ok_or_else(unsubscribed)?
            .map_err(describe)?;
        within(
            CALL_TIMEOUT,
            connection.call_method(
                Some(DESKTOP_PORTAL.0),
                DESKTOP_PORTAL.1,
                Some(GLOBAL_SHORTCUTS_INTERFACE),
                method,
                &body(token.clone()),
            ),
        )
        .await
        .ok_or_else(|| {
            PortalFailure::Unanswered(format!(
                "the global shortcuts portal did not take {method} within {} s",
                CALL_TIMEOUT.as_secs()
            ))
        })?
        .map_err(describe)?;
        let response = match response_timeout {
            Some(response_timeout) => within(response_timeout, responses.next()).await.flatten(),
            None => responses.next().await,
        };
        let Some(response) = response else {
            // The request shows nothing.
            let _ = within(CALL_TIMEOUT, request.call_method("Close", &())).await;
            return Err(PortalFailure::Unanswered(format!("the global shortcuts portal did not answer {method}")));
        };
        let (response_code, results): (u32, HashMap<String, OwnedVariant>) =
            response.body().deserialize().map_err(describe)?;
        if response_code == SUCCESS_RESPONSE {
            Ok(results)
        } else {
            Err(PortalFailure::Answered(format!(
                "the global shortcuts portal refused {method}, or the user cancelled its dialog"
            )))
        }
    })
}

/// Calls `method` of `interface` at `path` of `destination`, and waits at
/// most `CALL_TIMEOUT` for its reply.
pub(crate) fn bounded_call<B>(
    connection: &Connection,
    (destination, path, interface): (&str, &str, &str),
    method: &str,
    body: &B,
) -> Result<zbus::Message, String>
where
    B: zbus::export::serde::Serialize + DynamicType,
{
    zbus::block_on(within(CALL_TIMEOUT, connection.call_method(Some(destination), path, Some(interface), method, body)))
        .ok_or_else(|| format!("{destination} did not answer {method} within {} s", CALL_TIMEOUT.as_secs()))?
        .map_err(|error| format!("{destination}'s {method}: {error}"))
}

/// The output of `future`, or none if it takes longer than `timeout`.
pub(crate) async fn within<T>(timeout: Duration, future: impl Future<Output = T>) -> Option<T> {
    let timed_out = async {
        async_io::Timer::after(timeout).await;
        None
    };
    futures_lite::future::or(async { Some(future.await) }, timed_out).await
}

/// The options of a call, which the portal reads as a dictionary of variants.
pub(crate) type PortalOptions<'a> = HashMap<&'a str, Variant<'a>>;
