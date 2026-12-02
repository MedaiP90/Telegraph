// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginView` widget: navigation between the login pages.

mod imp;

use std::future::Future;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;
use telegraph_core::Error;

use super::code_page::TelegraphLoginCodePage;
use super::email_code_page::TelegraphLoginEmailCodePage;
use super::email_page::TelegraphLoginEmailPage;
use super::loading_page::TelegraphLoadingPage;
use super::password_page::TelegraphLoginPasswordPage;
use super::phone_page::TelegraphLoginPhonePage;
use super::placeholder_page::TelegraphLoginPlaceholderPage;
use super::qr_page::TelegraphLoginQrPage;
use super::registration_page::TelegraphLoginRegistrationPage;
use super::routing::{LoginPage, page_for_state};
use crate::session::Session;
use crate::ui::request::run_on_runtime;

/// Action of a page whose data can change while the step stays the same.
pub const REFRESH_ACTION: &str = "login.refresh";

/// A login page that can wait for a request.
pub trait BusyPage: IsA<adw::NavigationPage> {
    /// Blocks the inputs and shows progress while `busy` is true.
    fn show_busy(&self, busy: bool);

    /// Marks the input that caused the error of a request. The view shows the message.
    fn show_request_error(&self, _error: &Error) {}

    /// Runs a login request in the login view that holds the page. See
    /// [`TelegraphLoginView::run_request`].
    fn run_login_request(
        &self,
        request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
    ) {
        self.run_login_request_then(request, |_| {});
    }

    /// Like [`Self::run_login_request`]. Calls `on_success` if the request succeeds.
    fn run_login_request_then(
        &self,
        request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
        on_success: impl FnOnce(&Self) + 'static,
    ) {
        let view = self
            .upcast_ref::<adw::NavigationPage>()
            .ancestor(TelegraphLoginView::static_type())
            .and_downcast::<TelegraphLoginView>();
        if let Some(view) = view {
            view.run_request(self, request, on_success);
        }
    }
}

glib::wrapper! {
    /// The login flow. The state of its session selects the page.
    pub struct TelegraphLoginView(ObjectSubclass<imp::TelegraphLoginView>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginView {
    /// Runs a login request of a page.
    ///
    /// `page` is busy while the request runs. An error shows as a toast.
    pub fn run_request<P: BusyPage>(
        &self,
        page: &P,
        request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static,
        on_success: impl FnOnce(&P) + 'static,
    ) {
        page.show_busy(true);
        // The task is not owned by the page, so a strong reference makes no cycle.
        let page = page.clone();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = view)]
            self,
            async move {
                let result = run_on_runtime(request).await;
                page.show_busy(false);
                match result {
                    Ok(()) => on_success(&page),
                    Err(failure) => {
                        if let Some(error) = &failure.error {
                            page.show_request_error(error);
                        }
                        view.show_error(&failure.message);
                    }
                }
            }
        ));
    }

    /// Shows the error and goes back to the page of the state, if the user left it.
    fn show_error(&self, message: &str) {
        self.imp().toast_overlay.add_toast(adw::Toast::new(message));
        self.route();
    }

    /// Shows the page of the current authorization state.
    fn route(&self) {
        let Some(session) = self.session() else {
            return;
        };
        let page = page_for_state(session.authorization_state());
        let navigation = &self.imp().navigation_view;
        let visible_tag = navigation.visible_page().and_then(|visible| visible.tag());
        let visible_tag = visible_tag.as_deref();
        if visible_tag == Some(page.tag()) {
            return;
        }
        match page {
            LoginPage::Loading => navigation.replace(&[TelegraphLoadingPage::new().upcast()]),
            LoginPage::Phone => navigation.replace(&[new_page(page, &session)]),
            _ if visible_tag == Some(LoginPage::Phone.tag()) => {
                navigation.push(&new_page(page, &session));
            }
            // The previous step is not valid anymore. Back goes to the phone page.
            _ => navigation.replace(&[
                new_page(LoginPage::Phone, &session),
                new_page(page, &session),
            ]),
        }
    }

    /// Gives the new data of the same step to the visible page, for example after a resend
    /// or a new QR code link.
    fn refresh_page(&self) {
        if let Some(page) = self.imp().navigation_view.visible_page() {
            // A page without changing data has no such action. Then there is nothing to do.
            let _ = page.activate_action(REFRESH_ACTION, None);
        }
    }

    /// Restarts the login after the user went back. `TDLib` has no "go back" request (D-036).
    fn restart_login(&self) {
        // The pop leaves the phone page on top.
        let phone_page = self
            .imp()
            .navigation_view
            .visible_page()
            .and_downcast::<TelegraphLoginPhonePage>();
        let (Some(session), Some(page)) = (self.session(), phone_page) else {
            return;
        };
        let client = session.client();
        self.run_request(&page, async move { client.log_out().await }, |_| {});
    }
}

fn new_page(page: LoginPage, session: &Session) -> adw::NavigationPage {
    match page {
        LoginPage::Phone => TelegraphLoginPhonePage::new(session).upcast(),
        LoginPage::Code => TelegraphLoginCodePage::new(session).upcast(),
        LoginPage::EmailAddress => TelegraphLoginEmailPage::new(session).upcast(),
        LoginPage::EmailCode => TelegraphLoginEmailCodePage::new(session).upcast(),
        LoginPage::Password => TelegraphLoginPasswordPage::new(session).upcast(),
        LoginPage::OtherDevice => TelegraphLoginQrPage::new(session).upcast(),
        LoginPage::Registration => TelegraphLoginRegistrationPage::new(session).upcast(),
        _ => TelegraphLoginPlaceholderPage::new(page).upcast(),
    }
}
