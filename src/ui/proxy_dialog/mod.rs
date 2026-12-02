// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphProxyDialog` widget: the list of proxies of an account.

mod imp;
mod proxy_page;

use std::future::Future;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};
use telegraph_core::{AddedProxy, Client, ProxyKind};

use self::proxy_page::TelegraphProxyPage;
use super::request::run_on_runtime;
use crate::session::Session;

glib::wrapper! {
    /// Dialog to add, edit, enable, disable, and delete proxies.
    pub struct TelegraphProxyDialog(ObjectSubclass<imp::TelegraphProxyDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl TelegraphProxyDialog {
    /// Creates the dialog and loads the proxies of the session.
    pub fn new(session: &Session) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().session.set(session);
        dialog.load();
        dialog
    }

    fn client(&self) -> Client {
        self.imp().session.get().client()
    }

    fn load(&self) {
        let client = self.client();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            async move {
                match run_on_runtime(async move { client.get_proxies().await }).await {
                    Ok(proxies) => dialog.show_proxies(proxies),
                    Err(failure) => dialog.show_error(&failure.message),
                }
            }
        ));
    }

    /// Runs a request that changes the list, then loads the list again.
    fn change(&self, request: impl Future<Output = telegraph_core::Result<()>> + Send + 'static) {
        self.imp().proxy_group.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            async move {
                if let Err(failure) = run_on_runtime(request).await {
                    dialog.show_error(&failure.message);
                }
                dialog.imp().proxy_group.set_sensitive(true);
                // Also after an error: a check button must show the real state.
                dialog.load();
            }
        ));
    }

    fn show_error(&self, message: &str) {
        self.imp().toast_overlay.add_toast(adw::Toast::new(message));
    }

    fn show_proxies(&self, proxies: Vec<AddedProxy>) {
        let imp = self.imp();
        for row in imp.rows.take() {
            imp.proxy_group.remove(&row);
        }
        let rows: Vec<adw::ActionRow> = proxies.iter().map(|added| self.new_row(added)).collect();
        for row in &rows {
            imp.proxy_group.add(row);
        }
        imp.rows.replace(rows);
        imp.proxies.replace(proxies);
    }

    /// Creates the row of a proxy: a check button to enable it and a menu.
    fn new_row(&self, added: &AddedProxy) -> adw::ActionRow {
        let proxy = &added.proxy;
        let row = adw::ActionRow::builder()
            // The server is user input, not markup.
            .use_markup(false)
            .title(format!("{}:{}", proxy.server, proxy.port))
            .subtitle(type_name(&proxy.kind))
            .build();
        let check = self.new_enable_button(added);
        row.add_prefix(&check);
        row.set_activatable_widget(Some(&check));
        row.add_suffix(&new_menu_button(added.id));
        row
    }

    fn new_enable_button(&self, added: &AddedProxy) -> gtk::CheckButton {
        let check = gtk::CheckButton::builder()
            .active(added.is_enabled)
            .valign(gtk::Align::Center)
            .tooltip_text(gettext("Use This Proxy"))
            .build();
        // Connected after `active`, so that only the user triggers a request.
        let id = added.id;
        check.connect_toggled(glib::clone!(
            #[weak(rename_to = dialog)]
            self,
            move |check| dialog.set_enabled(id, check.is_active())
        ));
        check
    }

    fn set_enabled(&self, id: i32, enabled: bool) {
        let client = self.client();
        self.change(async move {
            if enabled {
                client.enable_proxy(id).await
            } else {
                client.disable_proxy().await
            }
        });
    }

    fn delete(&self, id: i32) {
        let client = self.client();
        self.change(async move { client.remove_proxy(id).await });
    }

    fn show_add_page(&self) {
        self.push_page(None);
    }

    fn show_edit_page(&self, id: i32) {
        let imp = self.imp();
        let added = imp.proxies.borrow().iter().find(|p| p.id == id).cloned();
        if let Some(added) = added {
            self.push_page(Some(added));
        }
    }

    fn push_page(&self, edited: Option<AddedProxy>) {
        let page = TelegraphProxyPage::new(self.imp().session.get(), edited);
        self.imp().navigation_view.push(&page);
    }
}

/// Menu of a row. The target of each action is the proxy ID.
fn new_menu_button(id: i32) -> gtk::MenuButton {
    let menu = gio::Menu::new();
    for (label, action) in [
        (gettext("_Edit"), "proxy.edit"),
        (gettext("_Delete"), "proxy.delete"),
    ] {
        let item = gio::MenuItem::new(Some(&label), None);
        item.set_action_and_target_value(Some(action), Some(&id.to_variant()));
        menu.append_item(&item);
    }
    gtk::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .menu_model(&menu)
        .valign(gtk::Align::Center)
        .tooltip_text(gettext("Proxy Options"))
        .css_classes(["flat"])
        .build()
}

/// Protocol names are not translated.
fn type_name(kind: &ProxyKind) -> &'static str {
    match kind {
        ProxyKind::Socks5 { .. } => "SOCKS5",
        ProxyKind::Http { .. } => "HTTP",
        ProxyKind::Mtproto { .. } => "MTProto",
    }
}
