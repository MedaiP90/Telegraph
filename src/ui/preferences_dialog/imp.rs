// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphPreferencesDialog`.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, gio, glib};

use super::DEBUG_LOGGING_KEY;
use crate::config;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/preferences_dialog.ui")]
pub struct TelegraphPreferencesDialog {
    #[template_child]
    pub debug_logging_row: TemplateChild<adw::SwitchRow>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphPreferencesDialog {
    const NAME: &'static str = "TelegraphPreferencesDialog";
    type Type = super::TelegraphPreferencesDialog;
    type ParentType = adw::PreferencesDialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphPreferencesDialog {
    #[template_callback]
    fn on_save_logs_activated(&self) {
        self.obj().save_logs();
    }
}

impl ObjectImpl for TelegraphPreferencesDialog {
    fn constructed(&self) {
        self.parent_constructed();
        gio::Settings::new(config::APP_ID)
            .bind(DEBUG_LOGGING_KEY, &*self.debug_logging_row, "active")
            .build();
    }
}

impl WidgetImpl for TelegraphPreferencesDialog {}
impl AdwDialogImpl for TelegraphPreferencesDialog {}
impl PreferencesDialogImpl for TelegraphPreferencesDialog {}
