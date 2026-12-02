// SPDX-License-Identifier: GPL-3.0-or-later

//! The connection state as a `GObject` enum, so that it can be a property.

use gtk::glib;
use telegraph_core::tdlib::enums;

/// Connection of a `Session` to the Telegram servers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, glib::Enum)]
#[enum_type(name = "TelegraphConnectionState")]
pub enum ConnectionState {
    WaitingForNetwork,
    ConnectingToProxy,
    Connecting,
    Updating,
    /// Also the value before the first report, so that no warning shows at startup.
    #[default]
    Ready,
}

impl From<enums::ConnectionState> for ConnectionState {
    fn from(state: enums::ConnectionState) -> Self {
        match state {
            enums::ConnectionState::WaitingForNetwork => Self::WaitingForNetwork,
            enums::ConnectionState::ConnectingToProxy => Self::ConnectingToProxy,
            enums::ConnectionState::Connecting => Self::Connecting,
            enums::ConnectionState::Updating => Self::Updating,
            enums::ConnectionState::Ready => Self::Ready,
        }
    }
}
