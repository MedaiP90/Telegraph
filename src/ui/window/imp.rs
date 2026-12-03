// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphWindow`.

use std::cell::OnceCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gio, glib};

use crate::config;
use crate::ui::login::TelegraphLoginView;
use crate::ui::main_view::{Step, TelegraphMainView};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/window.ui")]
pub struct TelegraphWindow {
    #[template_child]
    pub main_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    pub login_view: TemplateChild<TelegraphLoginView>,
    #[template_child]
    pub main_view: TemplateChild<TelegraphMainView>,
    pub settings: OnceCell<gio::Settings>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphWindow {
    const NAME: &'static str = "TelegraphWindow";
    type Type = super::TelegraphWindow;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        TelegraphLoginView::ensure_type();
        TelegraphMainView::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphWindow {
    fn constructed(&self) {
        self.parent_constructed();
        let window = self.obj();

        let close = gio::ActionEntry::builder("close")
            .activate(|window: &super::TelegraphWindow, _, _| window.close())
            .build();
        let proxy_settings = gio::ActionEntry::builder("proxy-settings")
            .activate(|window: &super::TelegraphWindow, _, _| window.show_proxy_settings())
            .build();
        let log_out = gio::ActionEntry::builder("log-out")
            .activate(|window: &super::TelegraphWindow, _, _| window.confirm_log_out())
            .build();
        let next_chat = gio::ActionEntry::builder("next-chat")
            .activate(|window: &super::TelegraphWindow, _, _| {
                window.imp().main_view.select_neighbor(Step::Next);
            })
            .build();
        let previous_chat = gio::ActionEntry::builder("previous-chat")
            .activate(|window: &super::TelegraphWindow, _, _| {
                window.imp().main_view.select_neighbor(Step::Previous);
            })
            .build();
        let show_folder = gio::ActionEntry::builder("show-folder")
            .parameter_type(Some(glib::VariantTy::UINT32))
            .activate(|window: &super::TelegraphWindow, _, parameter| {
                if let Some(position) = parameter.and_then(glib::Variant::get::<u32>) {
                    window.imp().main_view.show_folder_at(position);
                }
            })
            .build();
        let open_username = gio::ActionEntry::builder("open-username")
            .parameter_type(Some(glib::VariantTy::STRING))
            .activate(|window: &super::TelegraphWindow, _, parameter| {
                if let Some(name) = parameter.and_then(glib::Variant::get::<String>) {
                    window.open_username(name);
                }
            })
            .build();
        let open_user = gio::ActionEntry::builder("open-user")
            .parameter_type(Some(glib::VariantTy::INT64))
            .activate(|window: &super::TelegraphWindow, _, parameter| {
                if let Some(user_id) = parameter.and_then(glib::Variant::get::<i64>) {
                    window.open_user(user_id);
                }
            })
            .build();
        let open_chat = gio::ActionEntry::builder("open-chat")
            .parameter_type(Some(glib::VariantTy::INT64))
            .activate(|window: &super::TelegraphWindow, _, parameter| {
                if let Some(chat_id) = parameter.and_then(glib::Variant::get::<i64>) {
                    window.open_chat_by_id(chat_id);
                }
            })
            .build();
        // The chat header and menu use it. The chat info view enables it later.
        let show_chat_info = gio::SimpleAction::new("show-chat-info", None);
        show_chat_info.set_enabled(false);
        window.add_action(&show_chat_info);
        window.add_action_entries([
            close,
            proxy_settings,
            log_out,
            next_chat,
            previous_chat,
            show_folder,
            open_username,
            open_user,
            open_chat,
        ]);
        if config::PROFILE == "development" {
            window.add_css_class("devel");
            let check_chat_list = gio::ActionEntry::builder("debug-check-chat-list")
                .activate(|window: &super::TelegraphWindow, _, _| window.check_chat_list())
                .build();
            window.add_action_entries([check_chat_list]);
        }
        // `bind_session` enables them while the account is logged in.
        window.set_account_actions_enabled(false);

        window.set_icon_name(Some(config::APP_ID));

        let settings = gio::Settings::new(config::APP_ID);
        window.set_default_size(settings.int("window-width"), settings.int("window-height"));
        if settings.boolean("is-maximized") {
            window.maximize();
        }
        self.settings
            .set(settings)
            .expect("constructed runs once per window");
    }
}

impl WidgetImpl for TelegraphWindow {}

impl WindowImpl for TelegraphWindow {
    fn close_request(&self) -> glib::Propagation {
        if let Err(error) = self.save_window_state() {
            // TODO(M0-06): use tracing when logging exists.
            glib::g_warning!("telegraph", "cannot save window state: {error}");
        }
        self.parent_close_request()
    }
}

impl ApplicationWindowImpl for TelegraphWindow {}
impl AdwApplicationWindowImpl for TelegraphWindow {}

impl TelegraphWindow {
    /// Saves size and maximized state. The size is kept while maximized.
    fn save_window_state(&self) -> Result<(), glib::BoolError> {
        let settings = self
            .settings
            .get()
            .expect("settings are set in constructed");
        let window = self.obj();
        settings.set_boolean("is-maximized", window.is_maximized())?;
        if !window.is_maximized() {
            let (width, height) = window.default_size();
            settings.set_int("window-width", width)?;
            settings.set_int("window-height", height)?;
        }
        Ok(())
    }
}
