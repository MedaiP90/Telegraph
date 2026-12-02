// SPDX-License-Identifier: GPL-3.0-or-later

//! One `TDLib` client: one Telegram account with its own data directory.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_channel::Receiver;
use tdlib_rs::enums::{NetworkType, Update};
use tdlib_rs::functions;

use crate::error::{Error, Result};
use crate::log;
use crate::parameters::{API_HASH, API_ID, TdlibParameters};
use crate::router::Router;
use crate::runtime::Runtime;

/// `TDLib` error code for a request with a bad argument.
const CODE_BAD_REQUEST: i32 = 400;

/// Handle to a `TDLib` client. Clones share the same client.
#[derive(Clone, Debug)]
pub struct Client {
    inner: Arc<Inner>,
}

#[derive(Debug)]
struct Inner {
    id: i32,
    data_dir: PathBuf,
}

impl Client {
    /// Creates a `TDLib` client and returns it with its update channel.
    ///
    /// The first request sets the `TDLib` log verbosity. It also makes `TDLib`
    /// start the client, so the first update is `authorizationStateWaitTdlibParameters`.
    /// The channel closes when the client reaches `authorizationStateClosed`.
    #[must_use]
    pub fn start(data_dir: PathBuf) -> (Self, Receiver<Update>) {
        let id = tdlib_rs::create_client();
        let updates = Router::global().register(id);
        // `tdlib-rs` has no synchronous call, so the verbosity goes in the first request.
        Runtime::global().spawn(async move {
            let verbosity = i32::from(log::tdlib_verbosity());
            if let Err(error) = functions::set_log_verbosity_level(verbosity, id).await {
                tracing::warn!(
                    client_id = id,
                    "cannot set the TDLib log verbosity: {error:?}"
                );
            }
        });
        let client = Self {
            inner: Arc::new(Inner { id, data_dir }),
        };
        (client, updates)
    }

    /// Returns the `TDLib` client ID.
    #[must_use]
    pub fn id(&self) -> i32 {
        self.inner.id
    }

    /// Returns the directory where this client keeps its data.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.inner.data_dir
    }

    /// Answers `authorizationStateWaitTdlibParameters`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the parameters or a path is not valid UTF-8.
    pub async fn set_tdlib_parameters(&self, parameters: TdlibParameters) -> Result<()> {
        let database_directory = path_to_string(&parameters.database_directory)?;
        let files_directory = path_to_string(&parameters.files_directory)?;
        functions::set_tdlib_parameters(
            parameters.use_test_dc,
            database_directory,
            files_directory,
            String::new(),
            true,
            true,
            true,
            false,
            API_ID,
            API_HASH.to_owned(),
            parameters.system_language_code.clone(),
            parameters.device_model,
            String::new(),
            parameters.application_version,
            self.id(),
        )
        .await?;
        // The country names are English if this fails, so the login can continue.
        if let Err(error) = self.set_language(&parameters.system_language_code).await {
            tracing::warn!(client_id = self.id(), "cannot set the language: {error}");
        }
        Ok(())
    }

    /// Tells `TDLib` if the system has a network. `TDLib` cannot see this on a desktop.
    /// Each call also makes `TDLib` open its connections again.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn set_network_available(&self, available: bool) -> Result<()> {
        let network = if available {
            NetworkType::Other
        } else {
            NetworkType::None
        };
        functions::set_network_type(Some(network), self.id())
            .await
            .map_err(Error::from)
    }

    /// Closes the client. The update channel closes after `authorizationStateClosed`.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn close(&self) -> Result<()> {
        functions::close(self.id()).await.map_err(Error::from)
    }
}

/// `TDLib` takes paths as JSON text, so a path must be valid UTF-8.
fn path_to_string(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| Error::Tdlib {
            code: CODE_BAD_REQUEST,
            message: "path is not valid UTF-8".to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_to_string_accepts_utf8_path() {
        assert_eq!(path_to_string(Path::new("/data/db")).unwrap(), "/data/db");
    }

    #[test]
    fn path_to_string_rejects_invalid_utf8() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = Path::new(OsStr::from_bytes(b"/data/\xff"));
        assert!(matches!(
            path_to_string(path),
            Err(Error::Tdlib { code: 400, .. })
        ));
    }
}
