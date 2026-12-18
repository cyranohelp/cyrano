use std::time::{SystemTime, UNIX_EPOCH};

use aws_config::{BehaviorVersion, SdkConfig};
use aws_lambda_events::apigw::ApiGatewayWebsocketProxyRequest;
use aws_smithy_http_client::tls::Provider;
use aws_smithy_http_client::tls::rustls_provider::CryptoMode;
use cyrano_relay_server::{ConnectionId, RelayServer};

use crate::api_gateway_delivery::ApiGatewayDelivery;
use crate::dynamodb_relay_storage::DynamoDbRelayStorage;
use crate::relay_configuration::RelayConfiguration;

/// The relay server in the function, with its AWS clients, built once at
/// cold start.
pub(crate) struct LambdaRelayServer {
    relay_server: RelayServer<DynamoDbRelayStorage, ApiGatewayDelivery>,
}

impl LambdaRelayServer {
    pub(crate) async fn start(relay_configuration: RelayConfiguration) -> Self {
        // aws-lc-rs, the workspace's one crypto provider, as the process's
        // default and for the AWS SDK's client: its key exchange is
        // post-quantum hybrid wherever AWS offers it.
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let https_client =
            aws_smithy_http_client::Builder::new().tls_provider(Provider::Rustls(CryptoMode::AwsLc)).build_https();
        let sdk_config: SdkConfig =
            aws_config::defaults(BehaviorVersion::latest()).http_client(https_client).load().await;
        let management_config = aws_sdk_apigatewaymanagement::config::Builder::from(&sdk_config)
            .endpoint_url(&relay_configuration.callback_url)
            .build();
        let storage = DynamoDbRelayStorage {
            client: aws_sdk_dynamodb::Client::new(&sdk_config),
            table_name: relay_configuration.table_name,
        };
        let delivery =
            ApiGatewayDelivery { client: aws_sdk_apigatewaymanagement::Client::from_conf(management_config) };
        Self { relay_server: RelayServer::new(storage, delivery) }
    }

    /// Handles one event of API Gateway. An error fails the invocation: for
    /// `$connect`, API Gateway then refuses the connection.
    pub(crate) async fn handle(&self, request: ApiGatewayWebsocketProxyRequest) -> Result<(), String> {
        let connection_id =
            ConnectionId(request.request_context.connection_id.ok_or("API Gateway's event has no connection ID")?);
        let now = now();
        match request.request_context.event_type.as_deref().unwrap_or_default() {
            "CONNECT" => self.relay_server.connect(&connection_id, now).await.map_err(|failure| failure.to_string()),
            "MESSAGE" => {
                // A binary message is not one of the protocol's: as text, it
                // is answered as such.
                self.relay_server.receive(&connection_id, request.body.as_deref().unwrap_or_default(), now).await;
                Ok(())
            }
            "DISCONNECT" => {
                self.relay_server.disconnect(&connection_id, now).await.map_err(|failure| failure.to_string())
            }
            event_type => Err(format!("API Gateway's event has an unknown type {event_type:?}")),
        }
    }
}

/// The time, in milliseconds since the Unix epoch.
fn now() -> u64 {
    // A time before 1970 cannot come from the clock.
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX)
}
