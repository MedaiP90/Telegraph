// SPDX-License-Identifier: GPL-3.0-or-later

//! Property notifications of the objects that apply a new data value.

use gtk::glib;
use gtk::prelude::*;

/// Notifies each property whose flag is `true`. The handlers run after the last one.
pub(super) fn notify_changed(object: &impl IsA<glib::Object>, properties: &[(&str, bool)]) {
    let _freeze = object.freeze_notify();
    for (name, changed) in properties {
        if *changed {
            object.notify(name);
        }
    }
}
