// SPDX-License-Identifier: GPL-3.0-or-later

//! Gives the core the local time zone of a moment.

use gtk::glib;
use telegraph_core::LocalInstant;

/// Returns the moment with the UTC offset of its time zone.
pub fn local_instant(time: &glib::DateTime) -> LocalInstant {
    LocalInstant {
        unix: time.to_unix(),
        utc_offset: time.utc_offset().as_seconds(),
    }
}
