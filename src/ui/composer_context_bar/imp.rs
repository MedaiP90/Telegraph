// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphComposerContextBar`.

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gio, glib};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/composer_context_bar.ui")]
pub struct TelegraphComposerContextBar {
    #[template_child]
    title: TemplateChild<gtk::Label>,
    #[template_child]
    preview: TemplateChild<gtk::Label>,
    #[template_child]
    options_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    cancel_button: TemplateChild<gtk::Button>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphComposerContextBar {
    const NAME: &'static str = "TelegraphComposerContextBar";
    type Type = super::TelegraphComposerContextBar;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphComposerContextBar {}
impl WidgetImpl for TelegraphComposerContextBar {}
impl BinImpl for TelegraphComposerContextBar {}

impl TelegraphComposerContextBar {
    pub(super) fn show(&self, title: &str, preview: &str) {
        self.title.set_label(title);
        self.preview.set_label(preview);
    }

    pub(super) fn set_menu(&self, menu: &gio::MenuModel) {
        self.options_button.set_menu_model(Some(menu));
        self.options_button.set_visible(true);
        self.cancel_button.set_visible(false);
    }
}
