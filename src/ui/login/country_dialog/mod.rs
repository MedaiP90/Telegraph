// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphCountryDialog` widget: a country list with search.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::session::Country;

glib::wrapper! {
    /// Dialog to select a country by name or calling code.
    pub struct TelegraphCountryDialog(ObjectSubclass<imp::TelegraphCountryDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl TelegraphCountryDialog {
    /// Creates the dialog for a model of [`Country`] items.
    pub fn new(countries: &impl IsA<gio::ListModel>) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().filter_model.set_model(Some(countries));
        dialog
    }

    /// Calls `callback` with the selected country, then closes the dialog.
    pub fn connect_selected(&self, callback: impl Fn(&Country) + 'static) {
        self.imp().list_view.connect_activate(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            move |list_view, position| {
                let country = list_view
                    .model()
                    .and_then(|model| model.item(position))
                    .and_downcast::<Country>();
                if let Some(country) = country {
                    dialog.close();
                    callback(&country);
                }
            }
        ));
    }
}
