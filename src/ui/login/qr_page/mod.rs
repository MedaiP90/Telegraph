// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphLoginQrPage` widget: login with a QR code that another device scans.

mod imp;
mod texture;

use adw::subclass::prelude::*;
use gtk::glib;
use telegraph_core::{AuthorizationState as AuthorizationData, qr_matrix};

use super::routing::LoginPage;
use crate::session::Session;

glib::wrapper! {
    /// Shows the login link of the session as a QR code.
    pub struct TelegraphLoginQrPage(ObjectSubclass<imp::TelegraphLoginQrPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphLoginQrPage {
    /// Creates the page with the current link of the session.
    pub fn new(session: &Session) -> Self {
        let page: Self = glib::Object::builder()
            .property("tag", LoginPage::OtherDevice.tag())
            .property("title", LoginPage::OtherDevice.title())
            .build();
        page.imp()
            .session
            .set(session.clone())
            .expect("internal error: the session is set one time");
        page.refresh();
        page
    }

    /// Draws the current link. `TDLib` replaces the link before it expires.
    fn refresh(&self) {
        // The state can already be a later one. Then the old code stays until the page changes.
        let Some(AuthorizationData::WaitOtherDeviceConfirmation { link }) = self
            .imp()
            .session
            .get()
            .and_then(Session::authorization_data)
        else {
            return;
        };
        let texture = qr_matrix(&link.0).map(|matrix| texture::qr_texture(&matrix));
        if texture.is_none() {
            tracing::error!("the login link is too long for a QR code");
        }
        self.imp().picture.set_paintable(texture.as_ref());
    }
}
