// SPDX-License-Identifier: GPL-3.0-or-later

//! The chat folders of `TDLib`.

use tdlib_rs::types;

use super::chat_list::ChatListId;

/// Icon name that `TDLib` gives to the list of all chats.
const ALL_CHATS_ICON: &str = "All";

/// One entry of the folder switcher: a chat folder or the Main list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatFolderData {
    /// The chat list that the entry shows.
    pub list: ChatListId,
    /// Name of the folder. Empty for the Main list: the application names it.
    pub title: String,
    /// Emoji of the folder icon.
    pub icon: &'static str,
}

/// Returns the folders in their order, with the Main list at `main_position`.
///
/// A position outside the folders puts the Main list at the nearest end.
#[must_use]
pub fn chat_folders(folders: &[types::ChatFolderInfo], main_position: i32) -> Vec<ChatFolderData> {
    let mut entries: Vec<ChatFolderData> = folders
        .iter()
        .map(|folder| ChatFolderData {
            list: ChatListId::Folder(folder.id),
            // TODO(M6): render the custom emoji of the name.
            title: folder.name.text.text.clone(),
            icon: icon_emoji(&folder.icon.name),
        })
        .collect();
    let main = ChatFolderData {
        list: ChatListId::Main,
        title: String::new(),
        icon: icon_emoji(ALL_CHATS_ICON),
    };
    let position = usize::try_from(main_position).unwrap_or_default();
    entries.insert(position.min(entries.len()), main);
    entries
}

/// Returns the emoji of a `TDLib` folder icon name (D-051).
fn icon_emoji(name: &str) -> &'static str {
    match name {
        "All" => "💬",
        "Unread" => "✅",
        "Unmuted" => "🔔",
        "Bots" => "🤖",
        "Channels" => "📢",
        "Groups" => "👥",
        "Private" => "👤",
        "Setup" => "📋",
        "Cat" => "🐱",
        "Crown" => "👑",
        "Favorite" => "⭐",
        "Flower" => "🌹",
        "Game" => "🎮",
        "Home" => "🏠",
        "Love" => "❤️",
        "Mask" => "🎭",
        "Party" => "🍸",
        "Sport" => "⚽",
        "Study" => "🎓",
        "Trade" => "📈",
        "Travel" => "🏝️",
        "Work" => "💼",
        "Airplane" => "✈️",
        "Book" => "📕",
        "Light" => "💡",
        "Like" => "👍",
        "Money" => "💰",
        "Note" => "🎵",
        "Palette" => "🎨",
        // "Custom" and names that a newer TDLib adds.
        _ => "📁",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(id: i32, title: &str, icon: &str) -> types::ChatFolderInfo {
        let mut folder = types::ChatFolderInfo {
            id,
            ..types::ChatFolderInfo::default()
        };
        title.clone_into(&mut folder.name.text.text);
        icon.clone_into(&mut folder.icon.name);
        folder
    }

    fn lists(main_position: i32) -> Vec<ChatListId> {
        let folders = [folder(2, "Work", "Work"), folder(3, "News", "Channels")];
        chat_folders(&folders, main_position)
            .iter()
            .map(|entry| entry.list)
            .collect()
    }

    #[test]
    fn main_list_goes_to_its_position() {
        let (main, work, news) = (
            ChatListId::Main,
            ChatListId::Folder(2),
            ChatListId::Folder(3),
        );
        assert_eq!(lists(0), [main, work, news]);
        assert_eq!(lists(1), [work, main, news]);
    }

    #[test]
    fn bad_main_position_goes_to_an_end() {
        assert_eq!(lists(-1).first(), Some(&ChatListId::Main));
        assert_eq!(lists(9).last(), Some(&ChatListId::Main));
    }

    #[test]
    fn entry_has_the_title_and_the_emoji() {
        let entries = chat_folders(&[folder(2, "Pets", "Cat")], 0);
        assert_eq!(entries[1].title, "Pets");
        assert_eq!(entries[1].icon, "🐱");
        assert_eq!(icon_emoji("Unknown"), "📁");
    }
}
