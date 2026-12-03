// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphMainView` widget: the view of a logged in account.

mod imp;

use adw::subclass::prelude::*;
use gtk::glib;

use crate::session::Session;
pub use crate::ui::sidebar::Step;

glib::wrapper! {
    /// The chat list and the selected chat. A narrow view shows one of them.
    pub struct TelegraphMainView(ObjectSubclass<imp::TelegraphMainView>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphMainView {
    /// Shows the chats of the session.
    pub fn set_session(&self, session: &Session) {
        self.imp().sidebar.set_session(session);
    }

    /// Selects the chat before or after the selected one.
    pub fn select_neighbor(&self, step: Step) {
        self.imp().sidebar.select_neighbor(step);
    }

    /// Forgets the selected chat, for example after a log out.
    pub fn reset(&self) {
        let imp = self.imp();
        imp.sidebar.clear_selection();
        imp.sidebar.show_main_list();
        imp.split_view.set_show_content(false);
    }
}
