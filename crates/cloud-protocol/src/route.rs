/// A route of the server, with its method and path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// `GET`: no body; answers an [`Account`](crate::Account).
    Account,
    /// `POST` a [`RedeemInvitationRequest`](crate::RedeemInvitationRequest);
    /// answers the [`Account`](crate::Account) with its new plan.
    RedeemInvitation,
    /// `POST` a [`GuidanceRequest`](crate::GuidanceRequest); answers a
    /// [`GuidanceAnswer`](crate::GuidanceAnswer).
    Guidance,
    /// `POST` an [`EndConversationRequest`](crate::EndConversationRequest)
    /// when an AI support session's conversation ends; answers 204 with no body.
    EndConversation,
    /// `POST` a [`TranscriptionStreamRequest`](crate::TranscriptionStreamRequest);
    /// answers a [`TranscriptionStream`](crate::TranscriptionStream).
    TranscriptionStreams,
    /// `POST` a [`TranscriptionStreamUsage`](crate::TranscriptionStreamUsage)
    /// after a stream; answers 204 with no body.
    TranscriptionStreamUsage,
    /// `POST` a [`SpeechStreamRequest`](crate::SpeechStreamRequest); answers a
    /// [`SpeechStream`](crate::SpeechStream).
    SpeechStreams,
    /// `POST` a [`SpeechStreamUsage`](crate::SpeechStreamUsage) after a
    /// stream; answers 204 with no body.
    SpeechStreamUsage,
    /// `GET`, without authorization: no body; answers the commit the server
    /// was built from, `{"commit": "<hash>"}`: which commit production
    /// runs. The desktop app never calls it.
    Info,
}

impl Route {
    pub const ALL: [Route; 9] = [
        Route::Account,
        Route::RedeemInvitation,
        Route::Guidance,
        Route::EndConversation,
        Route::TranscriptionStreams,
        Route::TranscriptionStreamUsage,
        Route::SpeechStreams,
        Route::SpeechStreamUsage,
        Route::Info,
    ];

    pub fn method(self) -> &'static str {
        match self {
            Route::Account | Route::Info => "GET",
            Route::RedeemInvitation
            | Route::Guidance
            | Route::EndConversation
            | Route::TranscriptionStreams
            | Route::TranscriptionStreamUsage
            | Route::SpeechStreams
            | Route::SpeechStreamUsage => "POST",
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            Route::Account => "/v1/account",
            Route::RedeemInvitation => "/v1/invitations/redeem",
            Route::Guidance => "/v1/guidance",
            Route::EndConversation => "/v1/conversations/end",
            Route::TranscriptionStreams => "/v1/transcription-streams",
            Route::TranscriptionStreamUsage => "/v1/transcription-streams/usage",
            Route::SpeechStreams => "/v1/speech-streams",
            Route::SpeechStreamUsage => "/v1/speech-streams/usage",
            Route::Info => "/v1/info",
        }
    }

    /// Whether the request needs an OAuth access token.
    pub fn requires_authorization(self) -> bool {
        match self {
            Route::Account
            | Route::RedeemInvitation
            | Route::Guidance
            | Route::EndConversation
            | Route::TranscriptionStreams
            | Route::TranscriptionStreamUsage
            | Route::SpeechStreams
            | Route::SpeechStreamUsage => true,
            Route::Info => false,
        }
    }

    /// The route at `path`, whatever the method.
    pub fn at_path(path: &str) -> Option<Route> {
        Route::ALL.into_iter().find(|route| route.path() == path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_route_is_found_at_its_own_path() {
        // Exercise
        let found_routes: Vec<Option<Route>> = Route::ALL.iter().map(|route| Route::at_path(route.path())).collect();

        // Verify
        assert_eq!(found_routes, Route::ALL.map(Some).to_vec());
    }

    #[test]
    fn an_unknown_path_has_no_route() {
        // Exercise and verify
        assert_eq!(Route::at_path("/v1/unknown"), None);
    }
}
