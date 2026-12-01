// SPDX-License-Identifier: GPL-3.0-or-later

//! Log setup: `tracing` output on stderr and a bridge for `GLib` and GTK messages.

use std::io;

use glib::{LogField, LogLevel, LogWriterOutput};
use gtk::glib;
use tracing::Level;
use tracing_subscriber::EnvFilter;

use crate::config;

/// Filter used when `RUST_LOG` is not set.
const DEFAULT_FILTER: &str = "telegraph=info,telegraph_core=info";
/// Filter used when `RUST_LOG` is not set and the profile is `development`.
const DEVELOPMENT_FILTER: &str = "telegraph=debug,telegraph_core=debug";

/// Starts logging. Call it first in `main`, before any `GLib` or GTK call.
pub fn init() {
    let default_filter = if config::PROFILE == "development" {
        DEVELOPMENT_FILTER
    } else {
        DEFAULT_FILTER
    };
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .init();
    glib::log_set_writer_func(forward_to_tracing);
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
