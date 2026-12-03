// SPDX-License-Identifier: GPL-3.0-or-later

//! The chat folders of one account, as items of a `gio::ListStore`.

mod imp;

use gettextrs::gettext;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{ChatFolderData, ChatListId};

use super::ChatListModel;

glib::wrapper! {
    /// One entry of the folder switcher: a chat folder or the Main list.
    pub struct ChatFolder(ObjectSubclass<imp::ChatFolder>);
}

impl ChatFolder {
    /// Creates a folder. Its unread count follows the model of its chat list.
    fn new(list: ChatListId, chats: &ChatListModel) -> Self {
        let folder: Self = glib::Object::new();
        folder.imp().list.set(Some(list));
        for (source, target) in [
            ("unread-chat-count", "unread-count"),
            ("is-unread-muted", "is-unread-muted"),
        ] {
            chats
                .bind_property(source, &folder, target)
                .sync_create()
                .build();
        }
        folder
    }

    /// Returns the chat list of the folder.
    pub fn list(&self) -> ChatListId {
        self.imp()
            .list
            .get()
            .expect("internal error: ChatFolder::new sets the list")
    }

    fn update(&self, data: &ChatFolderData) {
        let title = match data.list {
            ChatListId::Main => gettext("All Chats"),
            ChatListId::Archive | ChatListId::Folder(_) => data.title.clone(),
        };
        if self.title() != title {
            self.set_title(title);
        }
        if self.icon() != data.icon {
            self.set_icon(data.icon);
        }
    }
}

/// Makes the store equal to `entries`. A folder that stays keeps its object.
///
/// The store changes one time, and only if the folders or their order changed.
pub fn update_folders(
    store: &gio::ListStore,
    entries: &[ChatFolderData],
    chat_list: impl Fn(ChatListId) -> ChatListModel,
) {
    let old: Vec<ChatFolder> = store.iter().filter_map(Result::ok).collect();
    let new: Vec<ChatFolder> = entries
        .iter()
        .map(|data| {
            let folder = old
                .iter()
                .find(|folder| folder.list() == data.list)
                .cloned()
                .unwrap_or_else(|| ChatFolder::new(data.list, &chat_list(data.list)));
            folder.update(data);
            folder
        })
        .collect();
    if old != new {
        store.splice(0, store.n_items(), &new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(list: ChatListId, title: &str) -> ChatFolderData {
        ChatFolderData {
            list,
            title: title.to_owned(),
            icon: "📁",
        }
    }

    fn folders(store: &gio::ListStore) -> Vec<ChatFolder> {
        store.iter().filter_map(Result::ok).collect()
    }

    fn apply(store: &gio::ListStore, entries: &[ChatFolderData]) {
        update_folders(store, entries, ChatListModel::new);
    }

    #[test]
    fn unchanged_ids_keep_their_objects() {
        let store = gio::ListStore::new::<ChatFolder>();
        let (work, news) = (ChatListId::Folder(2), ChatListId::Folder(3));
        apply(&store, &[data(work, "Work"), data(news, "News")]);
        let before = folders(&store);

        apply(&store, &[data(news, "News"), data(work, "Job")]);

        let after = folders(&store);
        assert_eq!(after, [before[1].clone(), before[0].clone()]);
        assert_eq!(after[1].title(), "Job");
    }

    #[test]
    fn rename_does_not_change_the_store() {
        let store = gio::ListStore::new::<ChatFolder>();
        let work = ChatListId::Folder(2);
        apply(&store, &[data(work, "Work")]);
        store.connect_items_changed(|_, _, _, _| panic!("the folders are the same"));

        apply(&store, &[data(work, "Job")]);
    }

    #[test]
    fn removed_folder_leaves_the_store() {
        let store = gio::ListStore::new::<ChatFolder>();
        let (work, news) = (ChatListId::Folder(2), ChatListId::Folder(3));
        apply(&store, &[data(work, "Work"), data(news, "News")]);

        apply(&store, &[data(news, "News")]);

        let lists: Vec<ChatListId> = folders(&store).iter().map(ChatFolder::list).collect();
        assert_eq!(lists, [news]);
    }

    #[test]
    fn unread_count_follows_the_chat_list() {
        let store = gio::ListStore::new::<ChatFolder>();
        let chats = ChatListModel::new(ChatListId::Folder(2));
        chats.set_unread_chat_counts(3, 0);

        update_folders(&store, &[data(ChatListId::Folder(2), "Work")], |_| {
            chats.clone()
        });
        let folder = folders(&store).remove(0);
        assert_eq!(folder.unread_count(), 3);
        assert!(folder.is_unread_muted());

        chats.set_unread_chat_counts(4, 1);
        assert_eq!(folder.unread_count(), 4);
        assert!(!folder.is_unread_muted());
    }
}
