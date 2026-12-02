// SPDX-License-Identifier: GPL-3.0-or-later

//! Log setup: `tracing` output on stderr, optional debug log files, and a bridge for `GLib`
//! and GTK messages.

use std::fs::{self, DirBuilder};
use std::io::{self, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use glib::{LogField, LogLevel, LogWriterOutput};
use gtk::glib;
use tracing::Level;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

use crate::config;

/// Filter used when `RUST_LOG` is not set.
const DEFAULT_FILTER: &str = "telegraph=info,telegraph_core=info";
/// Filter used when `RUST_LOG` is not set and the profile is `development`.
const DEVELOPMENT_FILTER: &str = "telegraph=debug,telegraph_core=debug";

/// Folder of the debug log files, below the state directory of the application.
const LOG_DIR: &str = "logs";
/// The log files can name users and chats: only the user can read them.
const LOG_DIR_MODE: u32 = 0o700;
/// Name parts of the application log: `telegraph.<date>.log`.
const LOG_FILE_PREFIX: &str = "telegraph";
const LOG_FILE_SUFFIX: &str = "log";
/// Number of daily application log files that stay on disk.
const MAX_LOG_FILES: usize = 5;
/// Name of the `TDLib` log file.
const TDLIB_LOG_FILE: &str = "tdlib.log";

/// Application log file. `None` while the debug logs are off.
static DEBUG_LOG: RwLock<Option<RollingFileAppender>> = RwLock::new(None);

/// Starts logging. Call it first in `main`, before any `GLib` or GTK call.
pub fn init() {
    let default_filter = if config::PROFILE == "development" {
        DEVELOPMENT_FILTER
    } else {
        DEFAULT_FILTER
    };
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));
    let stderr_layer = tracing_subscriber::fmt::layer()
        .with_writer(io::stderr)
        .with_filter(filter);
    // The file always gets debug messages, also when `RUST_LOG` shows less on stderr.
    let file_layer = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(|| DebugLogWriter)
        .with_filter(EnvFilter::new(DEVELOPMENT_FILTER));
    tracing_subscriber::registry()
        .with(stderr_layer)
        .with(file_layer)
        .init();
    glib::log_set_writer_func(forward_to_tracing);
}

/// Turns the debug log files of the application and of `TDLib` on or off.
///
/// For a running `TDLib` client, apply the log settings after this call.
///
/// # Errors
///
/// Returns an error if the log folder or file cannot be created. The logs are then off.
pub fn set_debug_logging(enabled: bool) -> io::Result<()> {
    let (appender, result) = match enabled.then(|| open_log(&log_dir())).transpose() {
        Ok(appender) => (appender, Ok(())),
        Err(error) => (None, Err(error)),
    };
    let tdlib_file = appender.is_some().then(|| log_dir().join(TDLIB_LOG_FILE));
    telegraph_core::log::set_tdlib_log_file(tdlib_file);
    *DEBUG_LOG
        .write()
        .expect("internal error: the log lock is not poisoned") = appender;
    result
}

/// Copies the debug log files into `destination` and returns the number of files.
///
/// # Errors
///
/// Returns an error if a file cannot be read or written.
pub fn export_logs(destination: &Path) -> io::Result<usize> {
    copy_files(&log_dir(), destination)
}

/// `$XDG_STATE_HOME/<APP_ID>/logs`.
fn log_dir() -> PathBuf {
    glib::user_state_dir().join(config::APP_ID).join(LOG_DIR)
}

fn open_log(directory: &Path) -> io::Result<RollingFileAppender> {
    DirBuilder::new()
        .recursive(true)
        .mode(LOG_DIR_MODE)
        .create(directory)?;
    RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(LOG_FILE_PREFIX)
        .filename_suffix(LOG_FILE_SUFFIX)
        .max_log_files(MAX_LOG_FILES)
        .build(directory)
        .map_err(io::Error::other)
}

/// Copies each file of `source`. A missing `source` has no files.
fn copy_files(source: &Path, destination: &Path) -> io::Result<usize> {
    let entries = match fs::read_dir(source) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let mut count = 0;
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            // Not `fs::copy`: it also sets permissions, which a portal folder can refuse.
            let mut input = fs::File::open(entry.path())?;
            let mut output = fs::File::create(destination.join(entry.file_name()))?;
            io::copy(&mut input, &mut output)?;
            count += 1;
        }
    }
    Ok(count)
}

/// Writes to the application log file. Drops the text while the debug logs are off.
struct DebugLogWriter;

impl Write for DebugLogWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match &*DEBUG_LOG
            .read()
            .expect("internal error: the log lock is not poisoned")
        {
            Some(appender) => appender.make_writer().write(buffer),
            None => Ok(buffer.len()),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        // The appender writes straight to the file.
        Ok(())
    }
}

/// Sends one `GLib` log record to `tracing`. GTK and libadwaita messages use this path too.
fn forward_to_tracing(level: LogLevel, fields: &[LogField<'_>]) -> LogWriterOutput {
    let field = |key: &str| {
        fields
            .iter()
            .find(|field| field.key() == key)
            .and_then(LogField::value_str)
            .unwrap_or_default()
    };
    let domain = field("GLIB_DOMAIN");
    let message = field("MESSAGE");
    // The domain is a field because the `tracing` target must be a constant.
    match tracing_level(level) {
        Level::ERROR => tracing::error!(target: "telegraph::glib", domain, "{message}"),
        Level::WARN => tracing::warn!(target: "telegraph::glib", domain, "{message}"),
        Level::INFO => tracing::info!(target: "telegraph::glib", domain, "{message}"),
        _ => tracing::debug!(target: "telegraph::glib", domain, "{message}"),
    }
    LogWriterOutput::Handled
}

fn tracing_level(level: LogLevel) -> Level {
    match level {
        LogLevel::Error | LogLevel::Critical => Level::ERROR,
        LogLevel::Warning => Level::WARN,
        LogLevel::Message | LogLevel::Info => Level::INFO,
        LogLevel::Debug => Level::DEBUG,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_files_copies_each_log_file() {
        let root = std::env::temp_dir().join(format!("telegraph-logs-{}", std::process::id()));
        let (source, destination) = (root.join("source"), root.join("destination"));
        fs::create_dir_all(source.join("folder")).expect("temp folder is writable");
        fs::create_dir_all(&destination).expect("temp folder is writable");
        fs::write(source.join("tdlib.log"), "line").expect("temp folder is writable");

        let count = copy_files(&source, &destination);
        let copy = fs::read_to_string(destination.join("tdlib.log"));
        fs::remove_dir_all(&root).expect("temp folder is writable");

        assert_eq!(count.ok(), Some(1));
        assert_eq!(copy.ok().as_deref(), Some("line"));
    }

    #[test]
    fn copy_files_accepts_missing_source() {
        let missing = Path::new("/nonexistent/telegraph");
        assert_eq!(copy_files(missing, missing).ok(), Some(0));
    }
}
