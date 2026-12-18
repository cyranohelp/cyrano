use aws_sdk_apigatewaymanagement::error::DisplayErrorContext;
use aws_sdk_apigatewaymanagement::primitives::Blob;
use cyrano_relay_server::{ConnectionId, RelayDelivery};
use cyrano_support_protocol::ServerMessage;

/// Sends to a connection through API Gateway's Management API, at the
/// stage's callback URL.
pub(crate) struct ApiGatewayDelivery {
    pub(crate) client: aws_sdk_apigatewaymanagement::Client,
}

impl RelayDelivery for ApiGatewayDelivery {
    async fn deliver(&self, connection_id: &ConnectionId, message: &ServerMessage) -> bool {
        let text = serde_json::to_string(message).expect("a server message as JSON");
        let post = self.client.post_to_connection().connection_id(&connection_id.0).data(Blob::new(text));
        match post.send().await {
            Ok(_) => true,
            Err(error) if error.as_service_error().is_some_and(|error| error.is_gone_exception()) => false,
            Err(error) => {
                eprintln!("cyrano-lambda-relay-server: PostToConnection: {}", DisplayErrorContext(error));
                true
            }
        }
    }
}
