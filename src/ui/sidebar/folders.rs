// SPDX-License-Identifier: GPL-3.0-or-later

//! The chat folders of the sidebar: one list page for each folder that the user opened.

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::ChatListId;

use super::{MAIN_TAG, imp};
use crate::session::{ChatFolder, Session};
use crate::ui::chat_list_page::TelegraphChatListPage;
use crate::ui::folder_switcher::{ACTION_NAME, MAIN_TARGET, folder_target};

impl imp::TelegraphSidebar {
    /// Shows the folders of the session in the tabs and adds the `show` action.
    pub(super) fn watch_folders(&self, session: &Session) {
        let show = gio::SimpleAction::new_stateful(
            ACTION_NAME,
            Some(glib::VariantTy::INT32),
            &MAIN_TARGET.to_variant(),
        );
        show.connect_activate(glib::clone!(
            #[weak(rename_to = sidebar)]
            self.obj(),
            move |_, parameter| {
                if let Some(target) = parameter.and_then(glib::Variant::get::<i32>) {
                    sidebar.imp().show_folder(target);
                }
            }
        ));
        self.folder_actions.add_action(&show);

        let folders = session.chat_folders();
        // The tabs connect after this handler, so they are built with the correct state.
        folders.connect_items_changed(glib::clone!(
            #[weak(rename_to = sidebar)]
            self.obj(),
            move |folders, _, _, _| sidebar.imp().drop_removed_folders(folders)
        ));
        self.folder_tabs.set_folders(&folders, &self.folder_actions);
    }

    /// Shows the list of the folder. An unknown folder changes nothing.
    pub(super) fn show_folder(&self, target: i32) {
        let Some(session) = self.session.borrow().clone() else {
            return;
        };
        let list = if target == MAIN_TARGET {
            ChatListId::Main
        } else if has_folder(&session.chat_folders(), target) {
            ChatListId::Folder(target)
        } else {
            return;
        };
        let page = self.folder_page(&session, list);
        self.folder_stack.set_visible_child(&page);
        if let Some(action) = self
            .folder_actions
            .lookup_action(ACTION_NAME)
            .and_downcast::<gio::SimpleAction>()
        {
            action.set_state(&target.to_variant());
        }
        self.update_archive_row(&session.chat_list(ChatListId::Archive));
        self.navigation.pop_to_tag(MAIN_TAG);
    }

    /// Shows the folder at the position of the switcher. The first position is 0.
    pub(super) fn show_folder_at(&self, position: u32) {
        let folder = self
            .session
            .borrow()
            .as_ref()
            .and_then(|session| session.chat_folders().item(position))
            .and_downcast::<ChatFolder>();
        if let Some(folder) = folder {
            self.show_folder(folder_target(folder.list()));
        }
    }

    /// Tells if the Main list is the shown folder.
    pub(super) fn shows_main_folder(&self) -> bool {
        self.folder_stack
            .visible_child()
            .is_none_or(|page| page == *self.main_page.upcast_ref::<gtk::Widget>())
    }

    /// Returns the page of the shown folder.
    pub(super) fn visible_folder_page(&self) -> TelegraphChatListPage {
        self.folder_stack
            .visible_child()
            .and_downcast()
            .unwrap_or_else(|| self.main_page.get())
    }

    /// Returns the page of the list. The first call for a folder creates it and loads chats.
    fn folder_page(&self, session: &Session, list: ChatListId) -> TelegraphChatListPage {
        if list == ChatListId::Main {
            return self.main_page.get();
        }
        let name = folder_target(list).to_string();
        if let Some(page) = self.folder_stack.child_by_name(&name).and_downcast() {
            return page;
        }
        let page: TelegraphChatListPage = glib::Object::new();
        page.set_session(session, list);
        self.bind_page(&page);
        self.folder_stack.add_named(&page, Some(&name));
        // The folder can have chats from another list, so the page does not ask by itself.
        session.chat_list(list).load_more(session.client());
        page
    }

    /// Removes the pages of the folders that left the store.
    fn drop_removed_folders(&self, folders: &gio::ListStore) {
        let main = self.main_page.upcast_ref::<gtk::Widget>();
        let removed: Vec<gtk::Widget> = self
            .folder_stack
            .observe_children()
            // The item type of this model is `GObject`, not `GtkWidget`.
            .iter::<glib::Object>()
            .filter_map(|child| child.ok().and_downcast::<gtk::Widget>())
            .filter(|page| page != main && !self.is_folder_page(page, folders))
            .collect();
        let shows_removed = self
            .folder_stack
            .visible_child()
            .is_some_and(|page| removed.contains(&page));
        if shows_removed {
            self.show_folder(MAIN_TARGET);
        }
        for page in removed {
            self.folder_stack.remove(&page);
        }
    }

    fn is_folder_page(&self, page: &gtk::Widget, folders: &gio::ListStore) -> bool {
        self.folder_stack
            .page(page)
            .name()
            .and_then(|name| name.parse().ok())
            .is_some_and(|target| has_folder(folders, target))
    }
}

fn has_folder(folders: &gio::ListStore, target: i32) -> bool {
    folders
        .iter::<ChatFolder>()
        .filter_map(Result::ok)
        .any(|folder| folder_target(folder.list()) == target)
}
