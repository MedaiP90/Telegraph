// SPDX-License-Identifier: GPL-3.0-or-later

//! What the input of the composer is for, without widgets.

use telegraph_core::{ComposerDocument, ReplyTarget};

/// The mode of the composer. An edit hides a reply until the edit ends.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ComposerMode {
    /// The input is a new message.
    Normal,
    /// The input is a new message that answers a message.
    Reply,
    /// The input is the new text of a message.
    Edit,
}

/// What a save of the edit mode must do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SaveStep {
    /// Nothing changed: leave the edit mode.
    Close,
    /// The text is empty: ask to delete the message.
    Delete,
    /// Send the new text.
    Send,
}

#[derive(Debug)]
struct Edit {
    message_id: i64,
    /// The input as it was right after it loaded the message.
    original: ComposerDocument,
    /// The input as it was before the edit mode.
    previous: ComposerDocument,
}

/// The state machine of the composer.
#[derive(Debug, Default)]
pub(super) struct ModeState {
    reply: Option<ReplyTarget>,
    edit: Option<Edit>,
}

impl ModeState {
    pub(super) fn mode(&self) -> ComposerMode {
        match (&self.edit, &self.reply) {
            (Some(_), _) => ComposerMode::Edit,
            (None, Some(_)) => ComposerMode::Reply,
            (None, None) => ComposerMode::Normal,
        }
    }

    pub(super) fn start_reply(&mut self, reply: ReplyTarget) {
        self.reply = Some(reply);
    }

    /// Returns the reply of the next new message.
    pub(super) fn reply(&self) -> Option<&ReplyTarget> {
        self.reply.as_ref()
    }

    /// Returns the message that the next new message answers.
    pub(super) fn replying_to(&self) -> Option<i64> {
        self.reply.as_ref().map(|reply| reply.message_id)
    }

    /// Ends the reply mode. Returns the reply that a new message must have.
    pub(super) fn take_reply(&mut self) -> Option<ReplyTarget> {
        self.reply.take()
    }

    /// Returns the message that the input changes.
    pub(super) fn editing(&self) -> Option<i64> {
        self.edit.as_ref().map(|edit| edit.message_id)
    }

    /// Starts to edit a message. `input` is the text that comes back after the edit. An
    /// edit that replaces another edit keeps the first of these texts.
    pub(super) fn start_edit(&mut self, message_id: i64, input: ComposerDocument) {
        let previous = self.edit.take().map_or(input, |edit| edit.previous);
        self.edit = Some(Edit {
            message_id,
            original: ComposerDocument::default(),
            previous,
        });
    }

    /// Records the input after it loaded the message, to find changes later.
    pub(super) fn set_original(&mut self, original: ComposerDocument) {
        if let Some(edit) = &mut self.edit {
            edit.original = original;
        }
    }

    pub(super) fn is_changed(&self, input: &ComposerDocument) -> bool {
        self.edit
            .as_ref()
            .is_some_and(|edit| edit.original != *input)
    }

    pub(super) fn save_step(&self, input: &ComposerDocument) -> SaveStep {
        if input.text().trim().is_empty() {
            SaveStep::Delete
        } else if self.is_changed(input) {
            SaveStep::Send
        } else {
            SaveStep::Close
        }
    }

    /// Ends the edit mode. Returns the text to put back in the input.
    pub(super) fn finish_edit(&mut self) -> Option<ComposerDocument> {
        self.edit.take().map(|edit| edit.previous)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(text: &str) -> ComposerDocument {
        ComposerDocument::new(text.to_owned(), Vec::new())
    }

    fn editing(message_id: i64, input: &str, loaded: &str) -> ModeState {
        let mut state = ModeState::default();
        state.start_edit(message_id, document(input));
        state.set_original(document(loaded));
        state
    }

    fn reply(message_id: i64) -> ReplyTarget {
        ReplyTarget {
            message_id,
            quote: None,
        }
    }

    #[test]
    fn an_edit_gives_back_the_previous_text() {
        let mut state = editing(7, "draft", "old");
        assert_eq!(state.mode(), ComposerMode::Edit);
        assert_eq!(state.finish_edit(), Some(document("draft")));
        assert_eq!(state.mode(), ComposerMode::Normal);
        assert_eq!(state.finish_edit(), None);
    }

    #[test]
    fn a_second_edit_keeps_the_first_previous_text() {
        let mut state = editing(7, "draft", "old");
        state.start_edit(8, document("old"));
        assert_eq!(state.editing(), Some(8));
        assert_eq!(state.finish_edit(), Some(document("draft")));
    }

    #[test]
    fn a_reply_comes_back_after_an_edit() {
        let mut state = ModeState::default();
        state.start_reply(reply(3));
        state.start_edit(7, document("answer"));
        assert_eq!(state.mode(), ComposerMode::Edit);
        state.finish_edit();
        assert_eq!(state.mode(), ComposerMode::Reply);
        assert_eq!(state.take_reply(), Some(reply(3)));
        assert_eq!(state.mode(), ComposerMode::Normal);
    }

    #[test]
    fn the_save_step_depends_on_the_input() {
        let state = editing(7, "", "old");
        assert_eq!(state.save_step(&document("old")), SaveStep::Close);
        assert_eq!(state.save_step(&document("new")), SaveStep::Send);
        assert_eq!(state.save_step(&document(" \n")), SaveStep::Delete);
        assert!(!state.is_changed(&document("old")));
    }

    #[test]
    fn nothing_changes_without_an_edit() {
        assert!(!ModeState::default().is_changed(&document("text")));
    }
}
