// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSidebar` widget: the Main chat list and the archive.

mod chat_actions;
mod imp;

use adw::subclass::prelude::*;
use gtk::glib;

use crate::session::{Chat, Session};
pub use crate::ui::chat_list_page::Step;

/// Tag of the root page of the navigation view.
const MAIN_TAG: &str = "main";
/// Tag of the page of the archived chats.
const ARCHIVE_TAG: &str = "archive";

glib::wrapper! {
    /// Shows the chat lists. `active-chat` is the chat that the user selected.
    pub struct TelegraphSidebar(ObjectSubclass<imp::TelegraphSidebar>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphSidebar {
    /// Shows the chats of the session. Call it one time.
    pub fn set_session(&self, session: &Session) {
        self.imp().set_session(session);
    }

    /// Selects the chat before or after the selected one in the visible list.
    pub fn select_neighbor(&self, step: Step) {
        let imp = self.imp();
        let page = if imp.navigation.visible_page_tag().as_deref() == Some(ARCHIVE_TAG) {
            &imp.archive_page
        } else {
            &imp.main_page
        };
        page.select_neighbor(step);
    }

    /// Removes the selection and the active chat.
    pub fn clear_selection(&self) {
        self.set_active_chat(None::<Chat>);
    }

    /// Goes back to the Main list, for example after a log out.
    pub fn show_main_list(&self) {
        self.imp().navigation.pop_to_tag(MAIN_TAG);
    }
}
