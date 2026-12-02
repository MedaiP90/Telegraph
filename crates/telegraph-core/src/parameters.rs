// SPDX-License-Identifier: GPL-3.0-or-later

//! Parameters for `setTdlibParameters` and the credentials built into the binary.

use std::path::{Path, PathBuf};
use std::{env, fs};

/// Environment variable that selects the Telegram test data centers.
pub const USE_TEST_DC_ENV: &str = "TELEGRAPH_USE_TEST_DC";

/// Device model when the system does not tell its name.
const FALLBACK_DEVICE_MODEL: &str = "Linux";

const OS_RELEASE_PATH: &str = "/etc/os-release";

// `allow`, not `expect`: the lint fires only for long API IDs, so an `expect` fails with a short ID.
#[allow(
    clippy::unreadable_literal,
    reason = "generated from the environment; the ID length is not known"
)]
mod generated {
    // Written by `build.rs`. It holds `API_ID` and `API_HASH`.
    include!(concat!(env!("OUT_DIR"), "/credentials.rs"));
}

pub(crate) use generated::{API_HASH, API_ID};

/// Settings that `TDLib` needs before it can start.
///
/// The API ID and hash are not here: they come from the build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TdlibParameters {
    /// Use the Telegram test data centers.
    pub use_test_dc: bool,
    /// Directory of the `TDLib` database.
    pub database_directory: PathBuf,
    /// Directory of the downloaded files.
    pub files_directory: PathBuf,
    /// IETF language tag of the system language, for example `en`.
    pub system_language_code: String,
    /// Name of the device, shown in the Telegram session list.
    pub device_model: String,
    /// Version of the application.
    pub application_version: String,
}

impl TdlibParameters {
    /// Builds the parameters for an account that keeps its data in `data_dir`.
    ///
    /// The test data center comes from `TELEGRAPH_USE_TEST_DC=1`. The device
    /// model comes from `PRETTY_NAME` in `/etc/os-release`.
    #[must_use]
    pub fn new(data_dir: &Path, system_language_code: &str, application_version: &str) -> Self {
        Self {
            use_test_dc: parse_use_test_dc(env::var(USE_TEST_DC_ENV).ok().as_deref()),
            database_directory: data_dir.join("db"),
            files_directory: data_dir.join("files"),
            system_language_code: system_language_code.to_owned(),
            device_model: device_model(),
            application_version: application_version.to_owned(),
        }
    }
}

/// Only the value `1` selects the test data centers.
fn parse_use_test_dc(value: Option<&str>) -> bool {
    value.is_some_and(|value| value.trim() == "1")
}

fn device_model() -> String {
    let os_release = fs::read_to_string(OS_RELEASE_PATH).ok();
    device_model_from(os_release.as_deref())
}

/// Reads `PRETTY_NAME` from the text of an `os-release` file.
fn device_model_from(os_release: Option<&str>) -> String {
    os_release
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        })
        .map(|value| value.trim().trim_matches(['"', '\'']).trim())
        .filter(|value| !value.is_empty())
        .map_or_else(|| FALLBACK_DEVICE_MODEL.to_owned(), str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_use_test_dc_accepts_only_one() {
        assert!(parse_use_test_dc(Some("1")));
        assert!(!parse_use_test_dc(Some("0")));
        assert!(!parse_use_test_dc(Some("true")));
        assert!(!parse_use_test_dc(Some("")));
        assert!(!parse_use_test_dc(None));
    }

    #[test]
    fn device_model_reads_quoted_pretty_name() {
        let text = "NAME=\"Manjaro\"\nPRETTY_NAME=\"Manjaro Linux\"\nID=manjaro\n";
        assert_eq!(device_model_from(Some(text)), "Manjaro Linux");
    }

    #[test]
    fn device_model_reads_unquoted_pretty_name() {
        assert_eq!(device_model_from(Some("PRETTY_NAME=Arch\n")), "Arch");
    }

    #[test]
    fn device_model_falls_back_without_pretty_name() {
        assert_eq!(device_model_from(Some("NAME=Foo\n")), FALLBACK_DEVICE_MODEL);
        assert_eq!(
            device_model_from(Some("PRETTY_NAME=\"\"\n")),
            FALLBACK_DEVICE_MODEL
        );
        assert_eq!(device_model_from(None), FALLBACK_DEVICE_MODEL);
    }

    #[test]
    fn new_puts_data_in_subdirectories() {
        let parameters = TdlibParameters::new(Path::new("/data/1"), "en", "1.2.3");
        assert_eq!(parameters.database_directory, Path::new("/data/1/db"));
        assert_eq!(parameters.files_directory, Path::new("/data/1/files"));
        assert_eq!(parameters.system_language_code, "en");
        assert_eq!(parameters.application_version, "1.2.3");
    }
}
