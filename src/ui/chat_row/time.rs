// SPDX-License-Identifier: GPL-3.0-or-later

//! The time of the last message in the format of the locale and the desktop.

use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{TimeStyle, time_style};

use crate::session::local_instant;

const INTERFACE_SCHEMA: &str = "org.gnome.desktop.interface";
const CLOCK_FORMAT_KEY: &str = "clock-format";

/// Returns a number that changes when the local day changes.
pub fn day_number(now: &glib::DateTime) -> i32 {
    now.year() * 1000 + now.day_of_year()
}

/// Returns the time of a message for the row. Empty if the date is not valid.
pub fn message_time(unix: i64, now: &glib::DateTime) -> String {
    let Ok(then) = glib::DateTime::from_unix_local(unix) else {
        return String::new();
    };
    let format = match time_style(local_instant(&then), local_instant(now)) {
        TimeStyle::Clock => clock_format(),
        TimeStyle::Weekday => "%a",
        TimeStyle::Date => "%x",
    };
    formatted(&then, format)
}

/// Returns the hour and minute of a message. Empty if the date is not valid.
pub fn clock_time(unix: i64) -> String {
    glib::DateTime::from_unix_local(unix)
        .map_or_else(|_| String::new(), |then| formatted(&then, clock_format()))
}

fn formatted(time: &glib::DateTime, format: &str) -> String {
    time.format(format)
        .map_or_else(|_| String::new(), |text| text.trim().to_owned())
}

/// Returns the clock format of the GNOME settings. Other desktops get the 24-hour clock.
fn clock_format() -> &'static str {
    thread_local! {
        static SETTINGS: Option<gio::Settings> = desktop_settings();
    }
    let is_twelve_hours = SETTINGS.with(|settings| {
        settings
            .as_ref()
            .is_some_and(|settings| settings.string(CLOCK_FORMAT_KEY) == "12h")
    });
    if is_twelve_hours { "%l:%M %p" } else { "%H:%M" }
}

/// `gio::Settings::new` aborts without the schema, so look for it first.
fn desktop_settings() -> Option<gio::Settings> {
    let schema = gio::SettingsSchemaSource::default()?.lookup(INTERFACE_SCHEMA, true)?;
    schema
        .has_key(CLOCK_FORMAT_KEY)
        .then(|| gio::Settings::new(INTERFACE_SCHEMA))
}
