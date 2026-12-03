// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphMainView` widget: the view of a logged in account.

mod imp;

use adw::subclass::prelude::*;
use gtk::glib;

use crate::session::{Chat, Session};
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
        self.imp().set_session(session);
    }

    /// Selects the chat before or after the selected one.
    pub fn select_neighbor(&self, step: Step) {
        self.imp().sidebar.select_neighbor(step);
    }

    /// Shows the chat folder at the position of the switcher. The first position is 0.
    pub fn show_folder_at(&self, position: u32) {
        self.imp().sidebar.show_folder_at(position);
    }

    /// Selects the chat and shows it.
    pub fn open_chat(&self, chat: &Chat) {
        self.imp().sidebar.set_active_chat(Some(chat));
    }

    /// Shows a short message over the chat.
    pub fn show_toast(&self, message: &str) {
        self.imp().chat_page.show_toast(message);
    }

    /// Forgets the selected chat, for example after a log out.
    pub fn reset(&self) {
        let imp = self.imp();
        imp.sidebar.clear_selection();
        imp.sidebar.show_main_list();
        imp.split_view.set_show_content(false);
    }
}
