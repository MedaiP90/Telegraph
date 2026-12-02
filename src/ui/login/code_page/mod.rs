// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginCodePage` widget: the login code of the account.

mod imp;
mod text;

use std::time::{Duration, Instant};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;
use telegraph_core::{Client, CodeInfo, CodeKind, Error};

use self::text::{CodeInput, countdown_label, resend_label, subtitle_for};
use super::login_view::BusyPage;
use super::routing::LoginPage;
use crate::session::Session;

const MILLIS_PER_SECOND: u128 = 1000;

/// Style class that marks the entry after a wrong code.
const ERROR_CLASS: &str = "error";

glib::wrapper! {
    /// The login step that checks the code that Telegram sent.
    pub struct TelegraphLoginCodePage(ObjectSubclass<imp::TelegraphLoginCodePage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginCodePage {
    /// Creates the page and shows the code that the session waits for.
    pub fn new(session: &Session) -> Self {
        let page: Self = glib::Object::builder()
            .property("tag", LoginPage::Code.tag())
            .property("title", LoginPage::Code.title())
            .build();
        page.imp()
            .session
            .set(session.clone())
            .expect("internal error: the session is set one time");
        page.refresh();
        page
    }

    /// Shows the current code of the session. Call it again when `TDLib` sends a new code.
    pub fn refresh(&self) {
        if let Some(info) = self.session().code_info() {
            self.show_code_info(&info);
        }
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("internal error: new sets the session")
    }

    fn client(&self) -> Client {
        self.session().client()
    }

    fn show_code_info(&self, info: &CodeInfo) {
        let imp = self.imp();
        let input = CodeInput::of(&info.kind);
        imp.input.set(Some(input));

        let phone = format!("+{}", info.phone_number.0.trim_start_matches('+'));
        // The description of a status page is markup, and the data comes from the server.
        let subtitle = glib::markup_escape_text(&subtitle_for(&info.kind, &phone));
        imp.status_page.set_description(Some(&subtitle));

        if let CodeKind::Fragment { url, .. } = &info.kind {
            imp.fragment_button.set_uri(&url.0);
        }
        imp.fragment_button
            .set_visible(matches!(info.kind, CodeKind::Fragment { .. }));

        let can_type = input != CodeInput::Unavailable;
        imp.form.set_visible(can_type);
        imp.next_button.set_visible(can_type);
        imp.code_row.set_input_purpose(match input {
            CodeInput::Digits(_) => gtk::InputPurpose::Digits,
            CodeInput::Text | CodeInput::Unavailable => gtk::InputPurpose::FreeForm,
        });
        imp.code_row.set_text("");
        imp.code_row.remove_css_class(ERROR_CLASS);

        imp.resend_button.set_visible(info.next_kind.is_some());
        let wait = Duration::from_secs(info.timeout_secs.into());
        imp.resend_at.set(Some(Instant::now() + wait));
        self.start_countdown();
        self.update_actions();
    }

    /// Cleans the typed text and sends the code when it has all its digits.
    fn check_input(&self) {
        let imp = self.imp();
        let Some(input) = imp.input.get() else {
            return;
        };
        let text = imp.code_row.text();
        let code = input.sanitize(&text);
        if code != text {
            // This calls `check_input` again with the clean text.
            imp.code_row.set_text(&code);
            imp.code_row.set_position(-1);
            return;
        }
        if !code.is_empty() {
            imp.code_row.remove_css_class(ERROR_CLASS);
        }
        self.update_actions();
        if input.is_complete(&code) {
            // The action is disabled while a request runs, so one code goes out one time.
            let _ = self.activate_action("login.next", None);
        }
    }

    fn update_actions(&self) {
        let imp = self.imp();
        let idle = !imp.busy.get();
        let has_code = !imp.code_row.text().trim().is_empty();
        self.action_set_enabled("login.next", idle && has_code);
        self.action_set_enabled("login.resend", idle && self.seconds_to_resend() == 0);
    }

    fn submit(&self) {
        let client = self.client();
        let code = self.imp().code_row.text().trim().to_owned();
        self.run_login_request(async move { client.check_code(&code).await });
    }

    fn resend(&self) {
        let client = self.client();
        self.run_login_request(async move { client.resend_code().await });
    }

    /// Returns the wait before a resend, rounded up.
    fn seconds_to_resend(&self) -> u32 {
        let Some(resend_at) = self.imp().resend_at.get() else {
            return 0;
        };
        let millis = resend_at
            .saturating_duration_since(Instant::now())
            .as_millis();
        u32::try_from(millis.div_ceil(MILLIS_PER_SECOND)).unwrap_or(u32::MAX)
    }

    /// Shows the time left on the resend button, or its normal label when the time is over.
    fn show_countdown(&self) {
        let seconds = self.seconds_to_resend();
        let next_kind = self.session().code_info().and_then(|info| info.next_kind);
        let label = match next_kind {
            Some(_) if seconds > 0 => countdown_label(seconds),
            Some(kind) => resend_label(&kind),
            // The button is hidden.
            None => return,
        };
        self.imp().resend_button.set_label(&label);
    }

    fn start_countdown(&self) {
        self.stop_countdown();
        self.show_countdown();
        if !self.is_mapped() || self.seconds_to_resend() == 0 {
            return;
        }
        let source = glib::timeout_add_seconds_local(
            1,
            glib::clone!(
                #[weak(rename_to = page)]
                self,
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || page.tick()
            ),
        );
        self.imp().countdown.replace(Some(source));
    }

    fn tick(&self) -> glib::ControlFlow {
        self.show_countdown();
        if self.seconds_to_resend() > 0 {
            return glib::ControlFlow::Continue;
        }
        // GLib removes the source after `Break`. A second removal panics.
        self.imp().countdown.take();
        self.update_actions();
        glib::ControlFlow::Break
    }

    fn stop_countdown(&self) {
        if let Some(source) = self.imp().countdown.take() {
            source.remove();
        }
    }
}

impl BusyPage for TelegraphLoginCodePage {
    fn show_busy(&self, busy: bool) {
        let imp = self.imp();
        imp.busy.set(busy);
        imp.form.set_sensitive(!busy);
        imp.next_button.set_busy(busy);
        self.update_actions();
        // An insensitive form loses the keyboard focus. Give it back after the request.
        if !busy {
            imp.code_row.grab_focus_without_selecting();
        }
    }

    fn show_request_error(&self, error: &Error) {
        if *error == Error::InvalidCode {
            let code_row = &self.imp().code_row;
            code_row.set_text("");
            code_row.add_css_class(ERROR_CLASS);
        }
    }
}
