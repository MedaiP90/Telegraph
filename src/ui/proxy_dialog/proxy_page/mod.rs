// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphProxyPage` widget: the form of a new or an edited proxy.

mod imp;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use telegraph_core::{AddedProxy, InvalidProxyField, Proxy, ProxyKind};

use crate::session::Session;
use crate::ui::request::run_on_runtime;

/// Position of each protocol in the type row.
const SOCKS5_POSITION: u32 = 0;
const HTTP_POSITION: u32 = 1;
const MTPROTO_POSITION: u32 = 2;

/// Style class that marks an entry with a rejected value.
const ERROR_CLASS: &str = "error";

glib::wrapper! {
    /// Page of the proxy dialog that saves one proxy and then closes itself.
    pub struct TelegraphProxyPage(ObjectSubclass<imp::TelegraphProxyPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TelegraphProxyPage {
    /// Creates the page. With `edited`, the form starts with the data of that proxy.
    pub fn new(session: &Session, edited: Option<AddedProxy>) -> Self {
        let title = if edited.is_some() {
            gettext("Edit Proxy")
        } else {
            gettext("Add Proxy")
        };
        let page: Self = glib::Object::builder().property("title", title).build();
        page.imp().session.set(session);
        if let Some(added) = edited {
            page.imp()
                .edited
                .set((added.id, added.is_enabled))
                .expect("internal error: new sets the proxy one time");
            page.fill(&added.proxy);
        }
        page.update_fields();
        page
    }

    fn fill(&self, proxy: &Proxy) {
        let imp = self.imp();
        imp.server_row.set_text(&proxy.server);
        imp.port_row.set_value(f64::from(proxy.port));
        let position = match &proxy.kind {
            ProxyKind::Socks5 { username, password } => {
                self.fill_login(username, password);
                SOCKS5_POSITION
            }
            ProxyKind::Http {
                username,
                password,
                http_only,
            } => {
                self.fill_login(username, password);
                imp.http_only_row.set_active(*http_only);
                HTTP_POSITION
            }
            ProxyKind::Mtproto { secret } => {
                imp.secret_row.set_text(secret);
                MTPROTO_POSITION
            }
        };
        imp.type_row.set_selected(position);
    }

    fn fill_login(&self, username: &str, password: &str) {
        self.imp().username_row.set_text(username);
        self.imp().password_row.set_text(password);
    }

    /// Returns the proxy that the form describes.
    fn proxy(&self) -> Proxy {
        let imp = self.imp();
        let username = imp.username_row.text().to_string();
        let password = imp.password_row.text().to_string();
        let kind = match imp.type_row.selected() {
            HTTP_POSITION => ProxyKind::Http {
                username,
                password,
                http_only: imp.http_only_row.is_active(),
            },
            MTPROTO_POSITION => ProxyKind::Mtproto {
                secret: imp.secret_row.text().trim().to_owned(),
            },
            _ => ProxyKind::Socks5 { username, password },
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the adjustment of the row permits only 1 to 65535"
        )]
        let port = imp.port_row.value() as u16;
        Proxy {
            server: imp.server_row.text().trim().to_owned(),
            port,
            kind,
        }
    }

    /// Shows the fields of the selected protocol.
    fn update_fields(&self) {
        let imp = self.imp();
        let selected = imp.type_row.selected();
        imp.login_group.set_visible(selected != MTPROTO_POSITION);
        imp.http_only_row.set_visible(selected == HTTP_POSITION);
        imp.secret_group.set_visible(selected == MTPROTO_POSITION);
        self.update_validity();
    }

    /// Enables the save action for a valid input and marks a wrong secret.
    fn update_validity(&self) {
        let imp = self.imp();
        let validity = self.proxy().validate();
        // An empty secret is not complete yet, so it gets no error mark.
        let wrong_secret =
            validity == Err(InvalidProxyField::Secret) && !imp.secret_row.text().trim().is_empty();
        if wrong_secret {
            imp.secret_row.add_css_class(ERROR_CLASS);
        } else {
            imp.secret_row.remove_css_class(ERROR_CLASS);
        }
        imp.secret_error_label.set_visible(wrong_secret);
        self.action_set_enabled("proxy-page.save", !imp.busy.get() && validity.is_ok());
    }

    /// Saves the proxy. A new proxy is enabled at once. An edit keeps the enabled state.
    fn save(&self) {
        let client = self.imp().session.get().client();
        let proxy = self.proxy();
        let edited = self.imp().edited.get().copied();
        self.show_busy(true);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = page)]
            self,
            async move {
                let result = run_on_runtime(async move {
                    match edited {
                        Some((id, enabled)) => client.edit_proxy(id, proxy, enabled).await,
                        None => client.add_proxy(proxy, true).await,
                    }
                })
                .await;
                page.show_busy(false);
                match result {
                    Ok(()) => {
                        // The user can have left the page during the request.
                        let _ = page.activate_action("navigation.pop", None);
                    }
                    Err(failure) => {
                        let toast = adw::Toast::new(&failure.message);
                        page.imp().toast_overlay.add_toast(toast);
                    }
                }
            }
        ));
    }

    fn show_busy(&self, busy: bool) {
        self.imp().busy.set(busy);
        self.imp().form.set_sensitive(!busy);
        self.update_validity();
    }
}
