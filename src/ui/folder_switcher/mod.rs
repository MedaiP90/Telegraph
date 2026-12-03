// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphFolderSwitcher` widget: one toggle button for each chat folder.

mod imp;

use adw::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::ChatListId;

/// Prefix of the action group that shows folders.
const ACTION_GROUP: &str = "folder";
/// Name of the stateful action in that group. Its state is the shown folder.
pub const ACTION_NAME: &str = "show";
/// Full name of the action.
const ACTION: &str = "folder.show";
/// Action parameter of the Main list. `TDLib` folder IDs are positive.
pub const MAIN_TARGET: i32 = 0;

glib::wrapper! {
    /// Shows the folders as tabs, or as a rail when `vertical` is set.
    ///
    /// It is hidden if there are no folders.
    pub struct TelegraphFolderSwitcher(ObjectSubclass<imp::TelegraphFolderSwitcher>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphFolderSwitcher {
    /// Shows the `ChatFolder` items of the store. Call it one time.
    ///
    /// `actions` has the `ACTION_NAME` action that the buttons activate.
    pub fn set_folders(&self, folders: &gio::ListStore, actions: &gio::SimpleActionGroup) {
        self.imp().set_folders(folders, actions);
    }
}

/// Returns the action parameter that shows the list of a folder.
pub fn folder_target(list: ChatListId) -> i32 {
    match list {
        ChatListId::Folder(id) => id,
        ChatListId::Main | ChatListId::Archive => MAIN_TARGET,
    }
}
