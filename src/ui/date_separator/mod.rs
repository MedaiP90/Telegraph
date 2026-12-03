// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphDateSeparator` widget: the day above the first message of that day.

mod imp;

use gettextrs::gettext;
use gtk::glib;
use gtk::subclass::prelude::*;
use telegraph_core::{DateLabel, date_label};

use crate::session::local_instant;

glib::wrapper! {
    /// A message row shows it above its message.
    pub struct TelegraphDateSeparator(ObjectSubclass<imp::TelegraphDateSeparator>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphDateSeparator {
    /// Shows the day of the Unix timestamp and returns its text.
    // ponytail: "Today" stays after midnight until the row binds again. Add a day timer
    // like the one of the chat list if that matters.
    pub fn set_date(&self, unix: i64) -> String {
        let text = day_text(unix);
        self.imp().label.set_label(&text);
        text
    }
}

/// Returns the name of the local day. Empty if the date is not valid.
fn day_text(unix: i64) -> String {
    let (Ok(then), Ok(now)) = (
        glib::DateTime::from_unix_local(unix),
        glib::DateTime::now_local(),
    ) else {
        return String::new();
    };
    let format = match date_label(local_instant(&then), local_instant(&now)) {
        DateLabel::Today => return gettext("Today"),
        DateLabel::Yesterday => return gettext("Yesterday"),
        DateLabel::Weekday => "%A".to_owned(),
        // Translators: a date without the year. %-e is the day, %B is the month name.
        DateLabel::DayMonth => gettext("%-e %B"),
        // Translators: a date. %-e is the day, %B is the month name, %Y is the year.
        DateLabel::Full => gettext("%-e %B %Y"),
    };
    then.format(&format)
        .map_or_else(|_| String::new(), |text| text.to_string())
}
