// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphTermsDialog` widget: the Terms of Service of a new account.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;
use telegraph_core::{TermsOfService, pango_markup};

glib::wrapper! {
    /// Dialog that shows the terms. It can also ask the user to agree.
    pub struct TelegraphTermsDialog(ObjectSubclass<imp::TelegraphTermsDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl TelegraphTermsDialog {
    /// Creates the dialog that only shows the terms.
    pub fn new(terms: &TermsOfService) -> Self {
        let dialog: Self = glib::Object::new();
        dialog
            .imp()
            .text_label
            .set_markup(&pango_markup(&terms.text));
        dialog
    }

    /// Adds the "Agree" and "Decline" buttons. The answer closes the dialog. A user who closes
    /// the dialog in another way gives no answer.
    pub fn ask_consent(&self, on_agree: impl Fn() + 'static, on_decline: impl Fn() + 'static) {
        let imp = self.imp();
        imp.consent_buttons.set_visible(true);
        self.answer_with(&imp.agree_button, on_agree);
        self.answer_with(&imp.decline_button, on_decline);
    }

    fn answer_with(&self, button: &gtk::Button, on_answer: impl Fn() + 'static) {
        button.connect_clicked(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            move |_| {
                dialog.force_close();
                on_answer();
            }
        ));
    }
}
