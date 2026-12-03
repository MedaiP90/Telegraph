// SPDX-License-Identifier: GPL-3.0-or-later

//! The translated text of a chat action.

use gettextrs::{gettext, ngettext};
use telegraph_core::{ActionSummary, ChatActionKind as Kind};

/// The texts of one kind of action, before the translation.
struct Templates {
    /// Without a name, for the other person of a private chat.
    peer: &'static str,
    one_name: &'static str,
    two_names: &'static str,
    /// Singular and plural, for three or more members.
    count: (&'static str, &'static str),
}

/// Marks a text for `xgettext`. `action_text` translates it later.
const fn gettext_noop(text: &'static str) -> &'static str {
    text
}

/// Marks a plural text for `xgettext`. `action_text` translates it later.
const fn ngettext_noop(one: &'static str, many: &'static str) -> (&'static str, &'static str) {
    (one, many)
}

const TYPING: Templates = Templates {
    peer: gettext_noop("typing…"),
    one_name: gettext_noop("{name} is typing…"),
    two_names: gettext_noop("{name} and {name2} are typing…"),
    count: ngettext_noop("{n} person is typing…", "{n} people are typing…"),
};

const RECORDING_VOICE: Templates = Templates {
    peer: gettext_noop("recording a voice message…"),
    one_name: gettext_noop("{name} is recording a voice message…"),
    two_names: gettext_noop("{name} and {name2} are recording voice messages…"),
    count: ngettext_noop(
        "{n} person is recording a voice message…",
        "{n} people are recording voice messages…",
    ),
};

const RECORDING_VIDEO: Templates = Templates {
    peer: gettext_noop("recording a video…"),
    one_name: gettext_noop("{name} is recording a video…"),
    two_names: gettext_noop("{name} and {name2} are recording videos…"),
    count: ngettext_noop(
        "{n} person is recording a video…",
        "{n} people are recording videos…",
    ),
};

const UPLOADING_PHOTO: Templates = Templates {
    peer: gettext_noop("sending a photo…"),
    one_name: gettext_noop("{name} is sending a photo…"),
    two_names: gettext_noop("{name} and {name2} are sending photos…"),
    count: ngettext_noop(
        "{n} person is sending a photo…",
        "{n} people are sending photos…",
    ),
};

const UPLOADING_VIDEO: Templates = Templates {
    peer: gettext_noop("sending a video…"),
    one_name: gettext_noop("{name} is sending a video…"),
    two_names: gettext_noop("{name} and {name2} are sending videos…"),
    count: ngettext_noop(
        "{n} person is sending a video…",
        "{n} people are sending videos…",
    ),
};

const UPLOADING_DOCUMENT: Templates = Templates {
    peer: gettext_noop("sending a file…"),
    one_name: gettext_noop("{name} is sending a file…"),
    two_names: gettext_noop("{name} and {name2} are sending files…"),
    count: ngettext_noop(
        "{n} person is sending a file…",
        "{n} people are sending files…",
    ),
};

const CHOOSING_STICKER: Templates = Templates {
    peer: gettext_noop("choosing a sticker…"),
    one_name: gettext_noop("{name} is choosing a sticker…"),
    two_names: gettext_noop("{name} and {name2} are choosing stickers…"),
    count: ngettext_noop(
        "{n} person is choosing a sticker…",
        "{n} people are choosing stickers…",
    ),
};

const PLAYING_GAME: Templates = Templates {
    peer: gettext_noop("playing a game…"),
    one_name: gettext_noop("{name} is playing a game…"),
    two_names: gettext_noop("{name} and {name2} are playing a game…"),
    count: ngettext_noop(
        "{n} person is playing a game…",
        "{n} people are playing a game…",
    ),
};

const WATCHING_ANIMATIONS: Templates = Templates {
    peer: gettext_noop("watching animations…"),
    one_name: gettext_noop("{name} is watching animations…"),
    two_names: gettext_noop("{name} and {name2} are watching animations…"),
    count: ngettext_noop(
        "{n} person is watching animations…",
        "{n} people are watching animations…",
    ),
};

fn templates(kind: Kind) -> &'static Templates {
    match kind {
        Kind::Typing => &TYPING,
        Kind::RecordingVoice => &RECORDING_VOICE,
        Kind::RecordingVideo => &RECORDING_VIDEO,
        Kind::UploadingPhoto => &UPLOADING_PHOTO,
        Kind::UploadingVideo => &UPLOADING_VIDEO,
        Kind::UploadingDocument => &UPLOADING_DOCUMENT,
        Kind::ChoosingSticker => &CHOOSING_STICKER,
        Kind::PlayingGame => &PLAYING_GAME,
        Kind::WatchingAnimations => &WATCHING_ANIMATIONS,
    }
}

/// Returns the text of the actions. `show_names` is false in a private chat.
pub(super) fn action_text(summary: &ActionSummary<'_>, show_names: bool) -> String {
    let templates = templates(summary.kind);
    match summary.names.as_slice() {
        _ if !show_names => gettext(templates.peer),
        [name] => gettext(templates.one_name).replace("{name}", name),
        [first, second] => gettext(templates.two_names)
            .replace("{name}", first)
            .replace("{name2}", second),
        names => {
            let count = u32::try_from(names.len()).unwrap_or(u32::MAX);
            let (one, many) = templates.count;
            ngettext(one, many, count).replace("{n}", &count.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(names: &[&str], show_names: bool) -> String {
        let summary = ActionSummary {
            kind: Kind::Typing,
            names: names.to_vec(),
        };
        action_text(&summary, show_names)
    }

    #[test]
    fn the_text_depends_on_the_number_of_names() {
        assert_eq!(text(&["Ada"], false), "typing…");
        assert_eq!(text(&["Ada"], true), "Ada is typing…");
        assert_eq!(text(&["Ada", "Bob"], true), "Ada and Bob are typing…");
        assert_eq!(text(&["Ada", "Bob", "Cy"], true), "3 people are typing…");
    }
}
