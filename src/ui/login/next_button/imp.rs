// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphNextButton`.

use std::cell::Cell;
use std::marker::PhantomData;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphNextButton)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/next_button.ui")]
pub struct TelegraphNextButton {
    #[template_child]
    caption: TemplateChild<gtk::Label>,
    /// Text of the button, with a mnemonic. The default is "Next".
    #[property(set = Self::set_text)]
    text: PhantomData<String>,
    /// A request of the page runs.
    #[property(get, set)]
    busy: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphNextButton {
    const NAME: &'static str = "TelegraphNextButton";
    type Type = super::TelegraphNextButton;
    type ParentType = gtk::Button;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphNextButton {}

impl WidgetImpl for TelegraphNextButton {}
impl ButtonImpl for TelegraphNextButton {}

impl TelegraphNextButton {
    fn set_text(&self, text: &str) {
        self.caption.set_label(text);
    }
}
