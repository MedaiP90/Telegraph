// SPDX-License-Identifier: GPL-3.0-or-later

//! What the members of a chat do now, for example "typing".

use std::time::{Duration, Instant};

use tdlib_rs::enums;

use crate::model::chat::MessageSender;

/// An action stops when `TDLib` does not send it again in this time.
const ACTION_LIFETIME: Duration = Duration::from_secs(6);

/// Kind of a chat action that the application shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChatActionKind {
    /// Writes a message.
    Typing,
    /// Records a voice message, or sends it.
    RecordingVoice,
    /// Records a video or a video message.
    RecordingVideo,
    /// Sends a photo.
    UploadingPhoto,
    /// Sends a video or a video message.
    UploadingVideo,
    /// Sends a file.
    UploadingDocument,
    /// Selects a sticker.
    ChoosingSticker,
    /// Plays a game.
    PlayingGame,
    /// Watches the animation of an emoji.
    WatchingAnimations,
}

/// A member who does an action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionSender {
    /// The user or chat.
    pub id: MessageSender,
    /// Name to show.
    pub name: String,
}

/// One action text: the kind and the members who do it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionSummary<'a> {
    /// What the members do.
    pub kind: ChatActionKind,
    /// Their names, in the order of their start. Never empty.
    pub names: Vec<&'a str>,
}

#[derive(Debug)]
struct ActiveAction {
    sender: ActionSender,
    kind: ChatActionKind,
    received_at: Instant,
}

/// The actions of one chat. Each member has at most one action.
#[derive(Debug, Default)]
pub struct ChatActions(Vec<ActiveAction>);

impl ChatActionKind {
    /// Returns the kind to show. `None` stops the action of the member: `TDLib` cancelled
    /// it, or the application does not show it.
    #[must_use]
    pub fn from_tdlib(action: &enums::ChatAction) -> Option<Self> {
        use enums::ChatAction as Action;
        match action {
            Action::Typing => Some(Self::Typing),
            Action::RecordingVoiceNote | Action::UploadingVoiceNote(_) => {
                Some(Self::RecordingVoice)
            }
            Action::RecordingVideo | Action::RecordingVideoNote => Some(Self::RecordingVideo),
            Action::UploadingPhoto(_) => Some(Self::UploadingPhoto),
            Action::UploadingVideo(_) | Action::UploadingVideoNote(_) => Some(Self::UploadingVideo),
            Action::UploadingDocument(_) => Some(Self::UploadingDocument),
            Action::ChoosingSticker => Some(Self::ChoosingSticker),
            Action::StartPlayingGame => Some(Self::PlayingGame),
            Action::WatchingAnimations(_) => Some(Self::WatchingAnimations),
            Action::ChoosingLocation | Action::ChoosingContact | Action::Cancel => None,
        }
    }
}

impl ChatActions {
    /// Starts, refreshes, or (with no `kind`) stops the action of the sender.
    pub fn apply(&mut self, sender: ActionSender, kind: Option<ChatActionKind>, now: Instant) {
        let index = self.0.iter().position(|old| old.sender.id == sender.id);
        let Some(kind) = kind else {
            if let Some(index) = index {
                self.0.remove(index);
            }
            return;
        };
        let action = ActiveAction {
            sender,
            kind,
            received_at: now,
        };
        match index {
            Some(index) => self.0[index] = action,
            None => self.0.push(action),
        }
    }

    /// Removes the actions that `TDLib` did not send again in time.
    pub fn remove_expired(&mut self, now: Instant) {
        self.0
            .retain(|action| now.duration_since(action.received_at) < ACTION_LIFETIME);
    }

    /// Tells if no member does an action.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the oldest action and all members who do the same. `None` without actions.
    #[must_use]
    pub fn summary(&self) -> Option<ActionSummary<'_>> {
        let kind = self.0.first()?.kind;
        let names = self
            .0
            .iter()
            .filter(|action| action.kind == kind)
            .map(|action| action.sender.name.as_str())
            .collect();
        Some(ActionSummary { kind, names })
    }
}

#[cfg(test)]
mod tests {
    use tdlib_rs::types;

    use super::*;

    fn sender(id: i64, name: &str) -> ActionSender {
        ActionSender {
            id: MessageSender::User(id),
            name: name.to_owned(),
        }
    }

    fn names(actions: &ChatActions) -> Vec<&str> {
        actions
            .summary()
            .map_or_else(Vec::new, |summary| summary.names)
    }

    #[test]
    fn summary_has_the_names_of_each_member() {
        let now = Instant::now();
        let mut actions = ChatActions::default();
        assert_eq!(actions.summary(), None);

        for (id, name) in [(1, "Ada"), (2, "Bob"), (3, "Cy")] {
            actions.apply(sender(id, name), Some(ChatActionKind::Typing), now);
            assert_eq!(names(&actions).len(), usize::try_from(id).unwrap());
        }
        assert_eq!(names(&actions), ["Ada", "Bob", "Cy"]);
    }

    #[test]
    fn summary_shows_the_oldest_kind_only() {
        let now = Instant::now();
        let mut actions = ChatActions::default();
        actions.apply(sender(1, "Ada"), Some(ChatActionKind::Typing), now);
        actions.apply(sender(2, "Bob"), Some(ChatActionKind::ChoosingSticker), now);

        let summary = actions.summary().unwrap();
        assert_eq!(summary.kind, ChatActionKind::Typing);
        assert_eq!(summary.names, ["Ada"]);
    }

    #[test]
    fn no_kind_stops_only_that_member() {
        let now = Instant::now();
        let mut actions = ChatActions::default();
        actions.apply(sender(1, "Ada"), Some(ChatActionKind::Typing), now);
        actions.apply(sender(2, "Bob"), Some(ChatActionKind::Typing), now);

        actions.apply(sender(1, "Ada"), None, now);
        actions.apply(sender(3, "Cy"), None, now);

        assert_eq!(names(&actions), ["Bob"]);
    }

    #[test]
    fn actions_expire_unless_they_come_again() {
        let start = Instant::now();
        let later = start + Duration::from_secs(4);
        let mut actions = ChatActions::default();
        actions.apply(sender(1, "Ada"), Some(ChatActionKind::Typing), start);
        actions.apply(sender(2, "Bob"), Some(ChatActionKind::Typing), start);
        actions.apply(sender(1, "Ada"), Some(ChatActionKind::Typing), later);

        actions.remove_expired(start + ACTION_LIFETIME);
        assert_eq!(names(&actions), ["Ada"]);

        actions.remove_expired(later + ACTION_LIFETIME);
        assert!(actions.is_empty());
    }

    #[test]
    fn each_tdlib_action_has_its_kind() {
        use ChatActionKind as Kind;
        use enums::ChatAction as Action;

        let cases = [
            (Action::Typing, Some(Kind::Typing)),
            (Action::RecordingVoiceNote, Some(Kind::RecordingVoice)),
            (
                Action::UploadingVoiceNote(types::ChatActionUploadingVoiceNote::default()),
                Some(Kind::RecordingVoice),
            ),
            (Action::RecordingVideo, Some(Kind::RecordingVideo)),
            (Action::RecordingVideoNote, Some(Kind::RecordingVideo)),
            (
                Action::UploadingPhoto(types::ChatActionUploadingPhoto::default()),
                Some(Kind::UploadingPhoto),
            ),
            (
                Action::UploadingVideo(types::ChatActionUploadingVideo::default()),
                Some(Kind::UploadingVideo),
            ),
            (
                Action::UploadingVideoNote(types::ChatActionUploadingVideoNote::default()),
                Some(Kind::UploadingVideo),
            ),
            (
                Action::UploadingDocument(types::ChatActionUploadingDocument::default()),
                Some(Kind::UploadingDocument),
            ),
            (Action::ChoosingSticker, Some(Kind::ChoosingSticker)),
            (Action::StartPlayingGame, Some(Kind::PlayingGame)),
            (
                Action::WatchingAnimations(types::ChatActionWatchingAnimations::default()),
                Some(Kind::WatchingAnimations),
            ),
            (Action::ChoosingLocation, None),
            (Action::ChoosingContact, None),
            (Action::Cancel, None),
        ];
        for (action, kind) in cases {
            assert_eq!(ChatActionKind::from_tdlib(&action), kind, "{action:?}");
        }
    }
}
