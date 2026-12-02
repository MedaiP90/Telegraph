// SPDX-License-Identifier: GPL-3.0-or-later

//! Runs a login request and gives the text of its failure.

use std::future::Future;

use gettextrs::gettext;
use telegraph_core::{Error, Runtime};

use crate::session::user_message;

/// A login request that did not succeed.
pub struct RequestFailure {
    /// Error of the request. `None` if the task of the request failed.
    pub error: Option<Error>,
    /// Translated message for the user.
    pub message: String,
}

/// Runs the request on the runtime and writes a failure to the log.
///
/// # Errors
///
/// Returns a [`RequestFailure`] if the request or its task fails.
pub async fn run_on_runtime(
    request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
) -> Result<(), RequestFailure> {
    match Runtime::global().spawn(request).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => {
            tracing::warn!("login request failed: {error}");
            Err(RequestFailure {
                message: user_message(&error),
                error: Some(error),
            })
        }
        Err(error) => {
            tracing::error!("login request task failed: {error}");
            Err(RequestFailure {
                error: None,
                message: gettext("Something went wrong. Try again."),
            })
        }
    }
}
