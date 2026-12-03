// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphChatListPage` widget: the chats of one list.

mod imp;

use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;
use telegraph_core::ChatListId;

use crate::session::Session;

/// Screens of rows below the view that start the load of the next page.
const PRELOAD_SCREENS: f64 = 2.0;

glib::wrapper! {
    /// Shows one chat list and loads more chats near its end.
    ///
    /// `active-chat` is the highlighted chat. `avatar-size` is in pixels.
    pub struct TelegraphChatListPage(ObjectSubclass<imp::TelegraphChatListPage>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// Direction of a keyboard move in the chat list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    Next,
    Previous,
}

impl TelegraphChatListPage {
    /// Shows the chats of one list of the session. Call it one time.
    pub fn set_session(&self, session: &Session, list: ChatListId) {
        self.imp().set_session(session, list);
    }

    /// Returns the list that the page shows. `None` before `set_session`.
    pub fn list(&self) -> Option<ChatListId> {
        self.imp().list()
    }

    /// Selects the chat before or after the selected one, and scrolls to it.
    pub fn select_neighbor(&self, step: Step) {
        let imp = self.imp();
        let selected = Some(imp.selection.selected())
            .filter(|&position| position != gtk::INVALID_LIST_POSITION);
        let Some(position) = neighbor(selected, imp.selection.n_items(), step) else {
            return;
        };
        imp.selection.set_selected(position);
        imp.list_view
            .scroll_to(position, gtk::ListScrollFlags::NONE, None);
    }
}

/// Returns the position to select. The ends of the list do not wrap.
///
/// Without a selection, `Next` starts at the top and `Previous` at the bottom.
fn neighbor(selected: Option<u32>, length: u32, step: Step) -> Option<u32> {
    let last = length.checked_sub(1)?;
    Some(match (selected, step) {
        (None, Step::Next) => 0,
        (None, Step::Previous) => last,
        (Some(position), Step::Next) => position.saturating_add(1).min(last),
        (Some(position), Step::Previous) => position.saturating_sub(1),
    })
}

/// Tells if the view is near the end of the list. The values are those of its adjustment.
fn is_near_end(value: f64, page_size: f64, upper: f64) -> bool {
    upper - value - page_size < PRELOAD_SCREENS * page_size
}

/// Returns the name of the stack child that shows the state of the list.
fn visible_child(n_items: u32, is_fully_loaded: bool) -> &'static str {
    match (n_items, is_fully_loaded) {
        (0, false) => "loading",
        (0, true) => "empty",
        _ => "list",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbor_moves_and_stops_at_the_ends() {
        assert_eq!(neighbor(Some(1), 3, Step::Next), Some(2));
        assert_eq!(neighbor(Some(2), 3, Step::Next), Some(2));
        assert_eq!(neighbor(Some(1), 3, Step::Previous), Some(0));
        assert_eq!(neighbor(Some(0), 3, Step::Previous), Some(0));
    }

    #[test]
    fn neighbor_without_selection_starts_at_an_end() {
        assert_eq!(neighbor(None, 3, Step::Next), Some(0));
        assert_eq!(neighbor(None, 3, Step::Previous), Some(2));
    }

    #[test]
    fn neighbor_of_an_empty_list_is_none() {
        assert_eq!(neighbor(None, 0, Step::Next), None);
    }

    #[test]
    fn near_end_means_less_than_two_screens_below() {
        assert!(!is_near_end(0.0, 100.0, 300.0));
        assert!(is_near_end(1.0, 100.0, 300.0));
        // A list without a size is not near its end.
        assert!(!is_near_end(0.0, 0.0, 0.0));
    }

    #[test]
    fn empty_list_shows_the_spinner_until_it_is_loaded() {
        assert_eq!(visible_child(0, false), "loading");
        assert_eq!(visible_child(0, true), "empty");
        assert_eq!(visible_child(1, false), "list");
    }
}
