// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphCountryDialog`.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib, pango};

use crate::session::Country;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/login/country_dialog.ui")]
pub struct TelegraphCountryDialog {
    #[template_child]
    pub list_view: TemplateChild<gtk::ListView>,
    #[template_child]
    pub filter_model: TemplateChild<gtk::FilterListModel>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphCountryDialog {
    const NAME: &'static str = "TelegraphCountryDialog";
    type Type = super::TelegraphCountryDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        // The template looks up a property of this type.
        Country::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[gtk::template_callbacks]
impl TelegraphCountryDialog {
    /// Enter in the search field selects the first result.
    #[template_callback]
    fn on_search_activated(&self) {
        if self.filter_model.n_items() > 0 {
            self.list_view.emit_by_name::<()>("activate", &[&0_u32]);
        }
    }

    /// The search field takes Escape, so close the dialog here.
    #[template_callback]
    fn on_search_stopped(&self) {
        self.obj().close();
    }
}

impl ObjectImpl for TelegraphCountryDialog {
    fn constructed(&self) {
        self.parent_constructed();
        self.list_view.set_factory(Some(&row_factory()));
    }
}

impl WidgetImpl for TelegraphCountryDialog {}
impl AdwDialogImpl for TelegraphCountryDialog {}

/// Creates the rows: flag, name, and calling code.
fn row_factory() -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let row = gtk::Box::builder()
            .spacing(12)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(6)
            .margin_end(6)
            .build();
        row.append(&gtk::Label::new(None));
        let name = gtk::Label::builder()
            .hexpand(true)
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        row.append(&name);
        let code = gtk::Label::builder()
            .css_classes(["dimmed", "numeric"])
            .build();
        row.append(&code);
        item.set_child(Some(&row));
    });
    factory.connect_bind(|_, item| bind_row(item));
    factory
}

/// Shows the country of the list item in its row.
fn bind_row(item: &glib::Object) {
    let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
        return;
    };
    let (Some(country), Some(row)) = (item.item().and_downcast::<Country>(), item.child()) else {
        return;
    };
    let texts = [country.flag(), country.name(), country.dial_code()];
    let mut label = row.first_child();
    for text in &texts {
        let Some(current) = label.and_downcast::<gtk::Label>() else {
            return;
        };
        current.set_label(text);
        label = current.next_sibling();
    }
    let [_, name, code] = texts;
    item.set_accessible_label(&format!("{name} {code}"));
}
