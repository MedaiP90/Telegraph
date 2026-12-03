// SPDX-License-Identifier: GPL-3.0-or-later

//! The data of a `TDLib` file and the requests that download it.

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::error::{Error, Result};

/// `TDLib` reads this offset and limit as "the whole file".
const WHOLE_FILE: i64 = 0;

/// The data of one file. File IDs are valid only for one client.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FileData {
    /// File identifier.
    pub id: i32,
    /// Size in bytes. The expected size while the exact size is unknown. 0 if unknown.
    pub size: i64,
    /// Number of bytes on this device.
    pub downloaded_size: i64,
    /// Path of the local file. Empty if there is none.
    pub local_path: String,
    /// A download is in progress.
    pub is_downloading: bool,
    /// The whole file is on this device.
    pub is_completed: bool,
}

impl From<types::File> for FileData {
    fn from(file: types::File) -> Self {
        let size = if file.size > 0 {
            file.size
        } else {
            file.expected_size
        };
        Self {
            id: file.id,
            size,
            downloaded_size: file.local.downloaded_size,
            local_path: file.local.path,
            is_downloading: file.local.is_downloading_active,
            is_completed: file.local.is_downloading_completed,
        }
    }
}

impl Client {
    /// Starts the download of a file and returns its state at this time.
    /// The next states come as `updateFile`.
    ///
    /// `priority` is from 1 (lowest) to 32.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn download_file(&self, file_id: i32, priority: i32) -> Result<FileData> {
        let synchronous = false;
        let enums::File::File(file) = functions::download_file(
            file_id,
            priority,
            WHOLE_FILE,
            WHOLE_FILE,
            synchronous,
            self.id(),
        )
        .await?;
        Ok(file.into())
    }

    /// Stops the download of a file.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn cancel_download_file(&self, file_id: i32) -> Result<()> {
        let only_if_pending = false;
        functions::cancel_download_file(file_id, only_if_pending, self.id())
            .await
            .map_err(Error::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tdlib_file(size: i64, expected_size: i64) -> types::File {
        types::File {
            id: 5,
            size,
            expected_size,
            local: types::LocalFile {
                path: "/files/photo.jpg".to_owned(),
                is_downloading_completed: true,
                downloaded_size: 10,
                ..types::LocalFile::default()
            },
            ..types::File::default()
        }
    }

    #[test]
    fn file_data_keeps_the_local_state() {
        assert_eq!(
            FileData::from(tdlib_file(10, 12)),
            FileData {
                id: 5,
                size: 10,
                downloaded_size: 10,
                local_path: "/files/photo.jpg".to_owned(),
                is_downloading: false,
                is_completed: true,
            }
        );
    }

    #[test]
    fn file_data_uses_the_expected_size_while_the_size_is_unknown() {
        assert_eq!(FileData::from(tdlib_file(0, 12)).size, 12);
    }
}
