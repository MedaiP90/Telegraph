// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphSidebar` widget: the chat lists of the folders and the archive.

mod chat_actions;
mod folders;
mod imp;
mod removal;

use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::session::{Chat, Session};
pub use crate::ui::chat_list_page::Step;
use crate::ui::folder_switcher::MAIN_TARGET;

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
            imp.archive_page.get()
        } else {
            imp.visible_folder_page()
        };
        page.select_neighbor(step);
    }

    /// Removes the selection and the active chat.
    pub fn clear_selection(&self) {
        self.set_active_chat(None::<Chat>);
    }

    /// Goes back to the Main list, for example after a log out.
    pub fn show_main_list(&self) {
        self.imp().show_folder(MAIN_TARGET);
        self.imp().navigation.pop_to_tag(MAIN_TAG);
    }

    /// Shows the folder at the position of the switcher. The first position is 0.
    pub fn show_folder_at(&self, position: u32) {
        self.imp().show_folder_at(position);
    }

    /// Returns the `folder` actions, for a folder switcher outside the sidebar.
    pub fn folder_actions(&self) -> gio::SimpleActionGroup {
        self.imp().folder_actions.clone()
    }
}
