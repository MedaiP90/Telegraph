// SPDX-License-Identifier: GPL-3.0-or-later

//! What happens when the user activates a part of a formatted text.

use adw::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};
use telegraph_core::{Link, LinkRange};

use super::TelegraphFormattedText;

/// Response IDs of the confirmation dialog.
const CANCEL_RESPONSE: &str = "cancel";
const OPEN_RESPONSE: &str = "open";

/// Activates the link that has the `href` which the label reports.
///
/// TODO(M4): put a bot command in the composer. TODO(M8): search for a tag.
pub(super) fn activate(text: &TelegraphFormattedText, links: &[LinkRange], href: &str) {
    let mut matching = links.iter().filter(|link| link.href == href).peekable();
    let Some(first) = matching.peek() else {
        return;
    };
    if first.link != Link::Spoiler {
        // Only a sponsored message has this action: it reports the click.
        let _ = text.activate_action("message.link-activated", None);
    }
    match &first.link {
        // Two links can have one address. Ask if one of them needs it.
        Link::Url { url, .. } => {
            let ask = matching.any(|link| {
                matches!(
                    link.link,
                    Link::Url {
                        needs_confirmation: true,
                        ..
                    }
                )
            });
            open_url(text, url, ask);
        }
        Link::Email(_) | Link::Phone(_) => launch(text, href),
        Link::User(id) => run_action(text, "win.open-user", &id.to_variant()),
        Link::Username(name) => run_action(text, "win.open-username", &name.to_variant()),
        Link::Hashtag(_) | Link::Cashtag(_) => show_toast(text, &gettext("Search comes later")),
        Link::BotCommand(_) => show_toast(text, &gettext("Bot commands come later")),
        Link::Spoiler => {
            // The action rebuilds this widget. Wait until the label ends its signal.
            let text = text.clone();
            glib::idle_add_local_once(move || {
                let _ = text.activate_action("message.reveal-spoilers", None);
            });
        }
    }
}

/// Opens a web address, after a question if `ask` is set.
pub(super) fn open_url(text: &TelegraphFormattedText, url: &str, ask: bool) {
    if ask {
        confirm(text, url.to_owned());
    } else {
        launch(text, url);
    }
}

fn run_action(text: &TelegraphFormattedText, name: &str, parameter: &glib::Variant) {
    if let Err(error) = text.activate_action(name, Some(parameter)) {
        tracing::debug!("cannot activate {name}: {error}");
    }
}

fn show_toast(text: &TelegraphFormattedText, message: &str) {
    run_action(text, "chat.show-toast", &message.to_variant());
}

/// Opens the address with the default application. It uses the portal in a sandbox.
fn launch(text: &TelegraphFormattedText, uri: &str) {
    let window = text.root().and_downcast::<gtk::Window>();
    gtk::UriLauncher::new(uri).launch(window.as_ref(), gio::Cancellable::NONE, |result| {
        if let Err(error) = result {
            // The error can contain the address, which is user data.
            tracing::warn!("cannot open a link: {:?}", error.kind::<gio::IOErrorEnum>());
        }
    });
}

fn confirm(text: &TelegraphFormattedText, url: String) {
    let body = gettext("Open {url}?").replace("{url}", &url);
    let dialog = adw::AlertDialog::new(Some(&gettext("Open Link?")), Some(&body));
    dialog.add_responses(&[
        (CANCEL_RESPONSE, &gettext("_Cancel")),
        (OPEN_RESPONSE, &gettext("_Open")),
    ]);
    dialog.set_default_response(Some(CANCEL_RESPONSE));
    dialog.set_close_response(CANCEL_RESPONSE);
    glib::spawn_future_local(glib::clone!(
        #[weak]
        text,
        async move {
            if dialog.choose_future(Some(&text)).await == OPEN_RESPONSE {
                launch(&text, &url);
            }
        }
    ));
}
