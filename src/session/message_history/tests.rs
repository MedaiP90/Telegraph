// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the history window. They give the answers of `TDLib` by hand.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use telegraph_core::tdlib::{enums, types};
use telegraph_core::{
    ChatData, MessageContentData, MessagePreviewData, SponsoredData, SponsoredMessages, Summary,
};

use super::*;
use crate::session::Replied;

/// A change of the model: position, removed items, and added items.
type Signal = (u32, u32, u32);

fn history_of(chat: ChatData) -> MessageHistory {
    let chat = Chat::new(chat, glib::Object::new::<glib::Object>());
    MessageHistory::new(chat, |_| None)
}

fn history() -> MessageHistory {
    history_of(ChatData::default())
}

fn message(id: i64) -> MessageData {
    MessageData {
        id,
        ..MessageData::default()
    }
}

fn messages(ids: &[i64]) -> Vec<MessageData> {
    ids.iter().copied().map(message).collect()
}

fn ids(history: &MessageHistory) -> Vec<i64> {
    history
        .iter::<Message>()
        .map(|message| message.expect("the model does not change").id())
        .collect()
}

fn item(history: &MessageHistory, position: u32) -> Message {
    history
        .item(position)
        .and_downcast()
        .expect("the position has a message")
}

fn signals(history: &MessageHistory) -> Rc<RefCell<Vec<Signal>>> {
    let signals = Rc::new(RefCell::new(Vec::new()));
    let record = Rc::clone(&signals);
    history.connect_items_changed(move |_, position, removed, added| {
        record.borrow_mut().push((position, removed, added));
    });
    signals
}

fn sent(old_id: i64, id: i64) -> MessageChange {
    MessageChange::Sent {
        old_id,
        message: Box::new(message(id)),
    }
}

#[test]
fn pages_prepend_and_append_without_duplicates() {
    let history = history();
    history.apply_page(HistoryPage::Older, messages(&[30, 20]));
    let signals = signals(&history);
    history.apply_page(HistoryPage::Older, messages(&[20, 10, 5]));
    history.apply_page(HistoryPage::Newer, messages(&[40, 30]));
    assert_eq!(ids(&history), [5, 10, 20, 30, 40]);
    // Only insertions: a prepend removes no item (D-024).
    assert_eq!(*signals.borrow(), [(0, 0, 2), (4, 0, 1)]);
}

#[test]
fn a_page_ends_when_it_is_full_or_adds_nothing() {
    let history = history();
    history.begin_load();
    assert!(history.apply_page(HistoryPage::Older, messages(&[100])));
    let full: Vec<i64> = (50..100).collect();
    assert!(!history.apply_page(HistoryPage::Older, messages(&full)));
    history.finish_load();
    assert!(history.has_older());

    history.begin_load();
    assert!(!history.apply_page(HistoryPage::Older, messages(&[50])));
    assert!(!history.has_older());
}

#[test]
fn only_one_page_loads_at_a_time() {
    let history = history();
    assert!(history.begin_load());
    assert!(!history.begin_load());
    history.reset();
    assert!(history.begin_load());
}

#[test]
fn a_new_message_waits_until_the_window_reaches_the_end() {
    let history = history();
    history.set_has_newer(true);
    history.apply_page(HistoryPage::Around(10), messages(&[10]));
    history.apply_change(MessageChange::New(Box::new(message(90))));
    assert_eq!(ids(&history), [10]);

    history.begin_load();
    history.apply_change(MessageChange::New(Box::new(message(30))));
    history.apply_page(HistoryPage::Newer, messages(&[20, 10]));
    assert_eq!(ids(&history), [10, 20]);
    history.apply_page(HistoryPage::Newer, messages(&[20]));
    assert_eq!(ids(&history), [10, 20, 30]);
    assert!(!history.has_newer());
}

#[test]
fn the_last_message_of_the_chat_ends_the_newer_pages() {
    let history = history_of(ChatData {
        last_message: Some(MessagePreviewData {
            id: 20,
            ..MessagePreviewData::default()
        }),
        ..ChatData::default()
    });
    history.set_has_newer(true);
    assert!(!history.apply_page(HistoryPage::Newer, messages(&[20, 10])));
    assert!(!history.has_newer());
}

#[test]
fn a_deleted_message_does_not_come_back_with_an_old_answer() {
    let history = history();
    history.apply_page(HistoryPage::Older, messages(&[30]));
    history.begin_load();
    history.apply_change(MessageChange::Deleted { ids: vec![20, 30] });
    history.apply_page(HistoryPage::Older, messages(&[20, 10]));
    assert_eq!(ids(&history), [10]);
}

#[test]
fn a_sent_message_keeps_its_row() {
    let history = history();
    history.apply_page(HistoryPage::Older, messages(&[11, 10]));
    let pending = item(&history, 1);
    let signals = signals(&history);
    history.apply_change(sent(11, 20));
    assert_eq!(ids(&history), [10, 20]);
    assert_eq!(item(&history, 1), pending);
    assert!(signals.borrow().is_empty());
}

#[test]
fn a_sent_message_moves_if_its_new_id_changes_the_order() {
    let history = history();
    history.apply_page(HistoryPage::Older, messages(&[12, 11, 10]));
    let pending = item(&history, 1);
    history.apply_change(sent(11, 20));
    assert_eq!(ids(&history), [10, 12, 20]);
    assert_eq!(item(&history, 2), pending);
}

#[test]
fn a_sent_message_does_not_duplicate_a_loaded_one() {
    let history = history();
    history.apply_page(HistoryPage::Older, messages(&[20, 11]));
    history.apply_change(sent(11, 20));
    assert_eq!(ids(&history), [20]);
}

#[test]
fn updates_change_the_loaded_message() {
    let history = history();
    history.apply_page(HistoryPage::Older, messages(&[10]));
    let content = MessageContentData::Unsupported(Summary::Voice);
    history.apply_change(MessageChange::Content {
        id: 10,
        content: content.clone(),
    });
    history.apply_change(MessageChange::Edited {
        id: 10,
        edit_date: 5,
    });
    history.apply_change(MessageChange::Pinned {
        id: 10,
        is_pinned: true,
    });
    let message = item(&history, 0);
    assert_eq!(message.content().0, content);
    assert_eq!(message.edit_date(), 5);
    assert!(message.is_pinned());
}

#[test]
fn the_separators_follow_the_window() {
    let history = history_of(ChatData {
        unread_count: 1,
        last_read_inbox_id: 10,
        ..ChatData::default()
    });
    history.apply_page(HistoryPage::Older, messages(&[20]));
    let first_loaded = item(&history, 0);
    assert!(first_loaded.starts_day());
    // The message before it is not loaded, so it can also be unread.
    assert!(!first_loaded.starts_unread());

    history.apply_page(HistoryPage::Older, messages(&[10]));
    assert!(!first_loaded.starts_day());
    assert!(first_loaded.starts_unread());
}

#[test]
fn every_property_is_readable() {
    let message = Message::new(MessageData::default(), None);
    for property in message.list_properties() {
        let _ = message.property_value(property.name());
    }
}

#[test]
fn the_store_returns_the_same_history_while_a_view_holds_it() {
    let store = HistoryStore::default();
    let first = store.open(1, history);
    assert_eq!(store.open(1, history), first);
    first.apply_page(HistoryPage::Older, messages(&[10]));
    store.clear();
    assert_eq!(first.n_items(), 0);
    assert_ne!(store.open(1, history), first);
}

/// A message of chat 0 that answers a message of the same chat.
fn reply(id: i64, target: i64) -> MessageData {
    let reply = types::MessageReplyToMessage {
        chat_id: 0,
        message_id: target,
        quote: None,
        checklist_task_id: 0,
        origin: None,
        origin_send_date: 0,
        content: None,
    };
    MessageData {
        reply_to: Some(enums::MessageReplyTo::Message(reply)),
        ..message(id)
    }
}

fn replied_content(message: &Message) -> Option<MessageContentData> {
    match message.replied() {
        Some(Replied::Found { data, .. }) => Some(data.content),
        _ => None,
    }
}

#[test]
fn a_loaded_target_fills_the_reply_and_follows_its_changes() {
    let history = history();
    history.apply_page(HistoryPage::Older, vec![message(1), reply(2, 1)]);
    let answer = item(&history, 1);

    assert!(history.fill_replied_from_window(&answer));
    assert_eq!(
        replied_content(&answer),
        Some(MessageContentData::default())
    );

    let content = MessageContentData::Unsupported(Summary::Voice);
    history.apply_change(MessageChange::Content {
        id: 1,
        content: content.clone(),
    });
    assert_eq!(replied_content(&answer), Some(content));

    history.apply_change(MessageChange::Deleted { ids: vec![1] });
    assert_eq!(answer.replied(), Some(Replied::Deleted));
}

#[test]
fn a_target_outside_the_window_is_not_filled() {
    let history = history();
    history.apply_page(HistoryPage::Older, vec![reply(2, 1)]);
    let answer = item(&history, 0);

    assert!(!history.fill_replied_from_window(&answer));
    assert_eq!(answer.replied(), None);
    assert_eq!(history.position_of(1), None);
    assert_eq!(history.position_of(2), Some(0));
}

#[test]
fn the_first_unread_message_is_known_when_it_loads() {
    let history = history_of(ChatData {
        unread_count: 2,
        last_read_inbox_id: 10,
        ..ChatData::default()
    });
    history.apply_page(HistoryPage::Around(10), messages(&[10]));
    assert_eq!(history.first_unread_id(), None);
    history.apply_page(HistoryPage::Around(10), messages(&[30, 20, 10]));
    assert_eq!(history.first_unread_id(), Some(20));
}

#[test]
fn the_end_of_a_page_is_reported() {
    let history = history();
    let count = Rc::new(RefCell::new(0));
    let record = Rc::clone(&count);
    history.connect_load_finished(move |_| *record.borrow_mut() += 1);
    history.begin_load();
    history.finish_load();
    assert_eq!(*count.borrow(), 1);
}

#[test]
fn a_sponsored_message_stays_below_the_newest_message() {
    let history = history();
    history.apply_page(HistoryPage::Older, messages(&[10]));
    let open_count = history
        .imp()
        .sponsored
        .borrow_mut()
        .begin_request()
        .expect("a new history has no request");
    let answer = SponsoredMessages {
        messages: vec![SponsoredData::default()],
        messages_between: 0,
    };
    history.apply_sponsored(open_count, Some(answer));
    let first = item(&history, 0);
    assert!(first.sponsored().is_some());

    history.apply_change(MessageChange::New(Box::new(message(20))));
    assert!(first.sponsored().is_none());
    assert!(item(&history, 1).sponsored().is_some());

    history.close_chat();
    assert!(item(&history, 1).sponsored().is_none());
}
