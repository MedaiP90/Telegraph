// SPDX-License-Identifier: GPL-3.0-or-later

//! Starts a client and logs the first authorization states.
//!
//! Run: `cargo run -p telegraph-core --example auth_state`
//! Set `TELEGRAPH_USE_TEST_DC=1` to use the Telegram test data centers.

use std::env;

use telegraph_core::tdlib::Update;
use telegraph_core::tdlib::enums::AuthorizationState;
use telegraph_core::{Client, Runtime, TdlibParameters};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("telegraph_core=debug,auth_state=info")
        .init();
    Runtime::global().handle().block_on(run());
}

async fn run() {
    let data_dir = env::temp_dir().join("telegraph-auth-state");
    let (client, updates) = Client::start(data_dir);
    while let Ok(update) = updates.recv().await {
        let Update::AuthorizationState(change) = update else {
            continue;
        };
        match change.authorization_state {
            AuthorizationState::WaitTdlibParameters => {
                tracing::info!("authorizationStateWaitTdlibParameters");
                let parameters = TdlibParameters::new(client.data_dir(), "en", "0.0.0");
                if let Err(error) = client.set_tdlib_parameters(parameters).await {
                    tracing::error!("set_tdlib_parameters failed: {error}");
                    break;
                }
            }
            AuthorizationState::WaitPhoneNumber => {
                tracing::info!("authorizationStateWaitPhoneNumber");
                break;
            }
            other => tracing::info!("authorization state: {}", state_name(&other)),
        }
    }
    if let Err(error) = client.close().await {
        tracing::warn!("close failed: {error}");
    }
    // Wait until TDLib reports that the client is closed.
    while updates.recv().await.is_ok() {}
}

fn state_name(state: &AuthorizationState) -> &'static str {
    match state {
        AuthorizationState::Closing => "Closing",
        AuthorizationState::Closed => "Closed",
        _ => "other",
    }
}
