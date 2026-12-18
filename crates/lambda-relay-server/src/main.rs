//! The relay server of `docs/support-protocol.md` on AWS: one Lambda function
//! behind API Gateway's WebSocket API, which invokes it for each connection's
//! `$connect`, `$disconnect` and message (`$default`). It keeps its state in
//! one DynamoDB table and sends to the connections through API Gateway's
//! Management API; `cyrano-relay-server` decides everything else.
//!
//! The configuration comes from the environment, read once at cold start;
//! `RelayConfiguration` lists the variables. It logs no room, no connection
//! and nothing that a client sent.

mod api_gateway_delivery;
mod attributes;
mod dynamodb_connections;
mod dynamodb_nameplates;
mod dynamodb_relay_storage;
mod dynamodb_rooms;
mod lambda_relay_server;
mod relay_configuration;

use std::sync::Arc;

use aws_lambda_events::apigw::ApiGatewayWebsocketProxyRequest;
use lambda_runtime::{Error, LambdaEvent, service_fn, tracing};
use serde_json::{Value, json};

use crate::lambda_relay_server::LambdaRelayServer;
use crate::relay_configuration::RelayConfiguration;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    let relay_configuration = RelayConfiguration::from_environment()?;
    let lambda_relay_server = Arc::new(LambdaRelayServer::start(relay_configuration).await);
    lambda_runtime::run(service_fn(move |event: LambdaEvent<ApiGatewayWebsocketProxyRequest>| {
        let lambda_relay_server = Arc::clone(&lambda_relay_server);
        async move {
            lambda_relay_server.handle(event.payload).await?;
            // What API Gateway expects of the routes' integration.
            Ok::<Value, Error>(json!({ "statusCode": 200 }))
        }
    }))
    .await
}
