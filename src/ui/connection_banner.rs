// SPDX-License-Identifier: GPL-3.0-or-later

//! Shows the connection state of a session in a banner.

use gettextrs::gettext;
use gtk::glib;

use crate::session::{ConnectionState, Session};

/// Keeps the banner up to date with the connection of the session.
pub fn bind_connection_banner(banner: &adw::Banner, session: &Session) {
    show_state(banner, session.connection_state());
    session.connect_connection_state_notify(glib::clone!(
        #[weak]
        banner,
        move |session| show_state(&banner, session.connection_state())
    ));
}

fn show_state(banner: &adw::Banner, state: ConnectionState) {
    let title = banner_title(state);
    // A hidden banner keeps its text, so the text does not vanish during the animation.
    if let Some(title) = &title {
        banner.set_title(title);
    }
    banner.set_revealed(title.is_some());
}

/// Returns the text for the state. `None` hides the banner.
///
/// `Updating` needs no text: the connection works.
fn banner_title(state: ConnectionState) -> Option<String> {
    match state {
        ConnectionState::WaitingForNetwork => Some(gettext("Waiting for network…")),
        ConnectionState::ConnectingToProxy => Some(gettext("Connecting to proxy…")),
        ConnectionState::Connecting => Some(gettext("Connecting…")),
        ConnectionState::Updating | ConnectionState::Ready => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_title_hides_the_banner_when_connected() {
        assert_eq!(banner_title(ConnectionState::Ready), None);
        assert_eq!(banner_title(ConnectionState::Updating), None);
    }

    #[test]
    fn banner_title_has_text_while_not_connected() {
        for state in [
            ConnectionState::WaitingForNetwork,
            ConnectionState::ConnectingToProxy,
            ConnectionState::Connecting,
        ] {
            assert!(banner_title(state).is_some(), "state {state:?}");
        }
    }
}
