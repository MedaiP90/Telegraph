// SPDX-License-Identifier: GPL-3.0-or-later

//! The header of a forwarded message.

use gettextrs::gettext;
use gtk::glib;

/// Schemes of the addresses of the header link.
const USER_SCHEME: &str = "user:";
const CHAT_SCHEME: &str = "chat:";

/// What the name in the header opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ForwardLink {
    User(i64),
    Chat(i64),
}

impl ForwardLink {
    pub fn from_href(href: &str) -> Option<Self> {
        if let Some(id) = href.strip_prefix(USER_SCHEME) {
            return id.parse().ok().map(Self::User);
        }
        href.strip_prefix(CHAT_SCHEME)?.parse().ok().map(Self::Chat)
    }

    /// Returns the action that opens the target, and its parameter.
    pub fn action(self) -> (&'static str, i64) {
        match self {
            Self::User(id) => ("win.open-user", id),
            Self::Chat(id) => ("win.open-chat", id),
        }
    }

    fn href(self) -> String {
        match self {
            Self::User(id) => format!("{USER_SCHEME}{id}"),
            Self::Chat(id) => format!("{CHAT_SCHEME}{id}"),
        }
    }
}

/// The first author of a forwarded message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForwardHeader {
    pub name: String,
    /// `None` if the author has no account or chat to open.
    pub link: Option<ForwardLink>,
}

impl ForwardHeader {
    /// Returns the text of the header, without markup.
    pub fn description(&self) -> String {
        template().replace("{name}", &self.name)
    }

    /// Returns the Pango markup of the header. The name is a link if it can open.
    pub fn markup(&self) -> String {
        let name = glib::markup_escape_text(&self.name);
        let name = match self.link {
            Some(link) => format!("<a href=\"{}\">{name}</a>", link.href()),
            None => name.to_string(),
        };
        glib::markup_escape_text(&template()).replace("{name}", &name)
    }
}

fn template() -> String {
    // Translators: {name} is the person or chat that wrote the forwarded message first.
    gettext("Forwarded from {name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_markup_escapes_the_name_and_links_it() {
        let header = ForwardHeader {
            name: "<Ada>".to_owned(),
            link: Some(ForwardLink::Chat(-5)),
        };
        assert_eq!(
            header.markup(),
            "Forwarded from <a href=\"chat:-5\">&lt;Ada&gt;</a>"
        );
        assert_eq!(header.description(), "Forwarded from <Ada>");
    }

    #[test]
    fn a_link_reads_its_own_address() {
        for link in [ForwardLink::User(7), ForwardLink::Chat(-7)] {
            assert_eq!(ForwardLink::from_href(&link.href()), Some(link));
        }
        assert_eq!(ForwardLink::from_href("https://example.org"), None);
    }
}
