// SPDX-License-Identifier: GPL-3.0-or-later

//! The dialogs of a sponsored message: information, report, and Premium.

use adw::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::SponsoredReport;

use crate::session::Session;
use crate::ui::chat_page::TelegraphChatPage;
use crate::ui::request::run_on_runtime;

const CLOSE_RESPONSE: &str = "close";

/// Shows a text with a close button.
pub(super) fn show_info(parent: &gtk::Widget, heading: &str, body: &str) {
    let dialog = adw::AlertDialog::new(Some(heading), Some(body));
    dialog.add_response(CLOSE_RESPONSE, &gettext("_Close"));
    dialog.set_close_response(CLOSE_RESPONSE);
    dialog.present(Some(parent));
}

/// Tells how to remove the ads. Only the server hides them, for Premium users.
pub(super) fn show_premium_info(parent: &gtk::Widget) {
    // TODO(M15): open the Premium page of the application.
    show_info(
        parent,
        "Telegram Premium",
        &gettext(
            "Telegram Premium users can turn off ads in channels. You can subscribe in an official Telegram app.",
        ),
    );
}

/// Reports a sponsored message. It asks for the options that Telegram wants.
pub(super) fn start(row: &gtk::Widget, session: Session, chat_id: i64, message_id: i64) {
    // The list can use the row for another message: the page stays.
    let Some(page) = row.ancestor(TelegraphChatPage::static_type()) else {
        return;
    };
    glib::spawn_future_local(async move {
        let mut option_id = String::new();
        loop {
            let client = session.client();
            let answer = run_on_runtime(async move {
                client
                    .report_sponsored_message(chat_id, message_id, option_id)
                    .await
            })
            .await;
            match answer {
                Err(failure) => show_toast(&page, &failure.message),
                Ok(SponsoredReport::Reported) => {
                    show_toast(&page, &gettext("Ad reported"));
                }
                Ok(SponsoredReport::Failed) => {
                    show_toast(&page, &gettext("This ad is not available anymore"));
                }
                Ok(SponsoredReport::AdsHidden) => {
                    if let Some(history) = session.message_history(chat_id) {
                        history.remove_sponsored_hidden_by_server();
                    }
                    show_toast(&page, &gettext("Ads are now hidden"));
                }
                Ok(SponsoredReport::PremiumRequired) => show_premium_info(&page),
                Ok(SponsoredReport::ChooseOption { title, options }) => {
                    if let Some(chosen) = choose(&page, &title, options).await {
                        option_id = chosen;
                        continue;
                    }
                }
            }
            break;
        }
    });
}

/// Returns the identifier of the option that the user chose. `None` if they cancel.
async fn choose(
    parent: &gtk::Widget,
    title: &str,
    options: Vec<(String, String)>,
) -> Option<String> {
    let dialog = adw::AlertDialog::new(Some(title), None);
    // The response is the position: an option ID can be equal to the close response.
    for (position, (_, text)) in options.iter().enumerate() {
        dialog.add_response(&position.to_string(), &text.replace('_', "__"));
    }
    dialog.add_response(CLOSE_RESPONSE, &gettext("_Cancel"));
    dialog.set_close_response(CLOSE_RESPONSE);
    let position: usize = dialog.choose_future(Some(parent)).await.parse().ok()?;
    options.into_iter().nth(position).map(|(id, _)| id)
}

fn show_toast(page: &gtk::Widget, message: &str) {
    if let Err(error) = page.activate_action("chat.show-toast", Some(&message.to_variant())) {
        tracing::debug!("cannot show a toast: {error}");
    }
}
