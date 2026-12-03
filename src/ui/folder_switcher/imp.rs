// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphFolderSwitcher`.

use std::cell::Cell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gio, glib, pango};

use super::{ACTION, ACTION_GROUP, folder_target};
use crate::session::ChatFolder;
use crate::ui::chat_row::unread_badge;

/// Characters of a folder name that a button of the rail shows on one line.
const RAIL_TITLE_CHARS: i32 = 8;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphFolderSwitcher)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/folder_switcher.ui")]
pub struct TelegraphFolderSwitcher {
    #[template_child]
    viewport: TemplateChild<gtk::Viewport>,
    #[template_child]
    buttons: TemplateChild<gtk::Box>,
    /// A vertical switcher is a rail with icons. A horizontal one is a row of tabs.
    #[property(get, set = Self::set_vertical)]
    vertical: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphFolderSwitcher {
    const NAME: &'static str = "TelegraphFolderSwitcher";
    type Type = super::TelegraphFolderSwitcher;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphFolderSwitcher {}
impl WidgetImpl for TelegraphFolderSwitcher {}
impl BinImpl for TelegraphFolderSwitcher {}

impl TelegraphFolderSwitcher {
    pub(super) fn set_folders(&self, folders: &gio::ListStore, actions: &gio::SimpleActionGroup) {
        // On the parent of the buttons, and before they exist. `GTK` does not find a
        // group that an ancestor gets later.
        self.buttons
            .insert_action_group(ACTION_GROUP, Some(actions));
        // The store lives longer than the widget, so the handler holds a weak reference.
        folders.connect_items_changed(glib::clone!(
            #[weak(rename_to = switcher)]
            self.obj(),
            move |folders, _, _, _| switcher.imp().show_folders(folders)
        ));
        self.show_folders(folders);
    }

    fn set_vertical(&self, vertical: bool) {
        self.vertical.set(vertical);
        let (orientation, horizontal_policy, vertical_policy) = if vertical {
            (
                gtk::Orientation::Vertical,
                gtk::PolicyType::Never,
                gtk::PolicyType::External,
            )
        } else {
            (
                gtk::Orientation::Horizontal,
                gtk::PolicyType::External,
                gtk::PolicyType::Never,
            )
        };
        self.buttons.set_orientation(orientation);
        if let Some(scrolled) = self.viewport.parent().and_downcast::<gtk::ScrolledWindow>() {
            scrolled.set_policy(horizontal_policy, vertical_policy);
        }
    }

    /// Makes one button for each folder. The switcher hides if there are no folders.
    // ponytail: all buttons are new after a change. An account has few folders.
    fn show_folders(&self, folders: &gio::ListStore) {
        while let Some(button) = self.buttons.first_child() {
            self.buttons.remove(&button);
        }
        // The Main list alone is not a choice.
        let has_folders = folders.n_items() > 1;
        if has_folders {
            for folder in folders.iter::<ChatFolder>().filter_map(Result::ok) {
                self.buttons.append(&self.button(&folder));
            }
        }
        self.obj().set_visible(has_folders);
    }

    /// The `folder` actions make the button of the shown folder active.
    fn button(&self, folder: &ChatFolder) -> gtk::ToggleButton {
        let content = gtk::Box::new(self.buttons.orientation(), 4);
        let title = gtk::Label::new(None);
        folder
            .bind_property("title", &title, "label")
            .sync_create()
            .build();
        if self.vertical.get() {
            let icon = gtk::Label::builder()
                .css_classes(["title-2"])
                .accessible_role(gtk::AccessibleRole::Presentation)
                .build();
            folder
                .bind_property("icon", &icon, "label")
                .sync_create()
                .build();
            title.set_wrap(true);
            title.set_wrap_mode(pango::WrapMode::WordChar);
            title.set_lines(2);
            title.set_ellipsize(pango::EllipsizeMode::End);
            title.set_justify(gtk::Justification::Center);
            title.set_width_chars(RAIL_TITLE_CHARS);
            title.set_max_width_chars(RAIL_TITLE_CHARS);
            title.add_css_class("caption");
            content.append(&icon);
        }
        content.append(&title);
        content.append(&badge(folder));

        let button = gtk::ToggleButton::builder()
            .child(&content)
            .action_name(ACTION)
            .action_target(&folder_target(folder.list()).to_variant())
            .css_classes(["flat"])
            .build();
        // The rail cuts a long name.
        if self.vertical.get() {
            folder
                .bind_property("title", &button, "tooltip-text")
                .sync_create()
                .build();
        }
        // Keeps the shown folder visible, for example after a keyboard shortcut.
        let viewport = self.viewport.downgrade();
        button.connect_active_notify(move |button| {
            if let Some(viewport) = viewport.upgrade()
                && button.is_active()
            {
                viewport.scroll_to(button, None);
            }
        });
        button
    }
}

/// The unread counter of a folder. It is hidden at 0.
fn badge(folder: &ChatFolder) -> gtk::Label {
    let badge = gtk::Label::builder()
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();
    folder
        .bind_property("unread-count", &badge, "label")
        .transform_to(|_, count: i32| Some(unread_badge(count, false).unwrap_or_default()))
        .sync_create()
        .build();
    folder
        .bind_property("unread-count", &badge, "visible")
        .transform_to(|_, count: i32| Some(unread_badge(count, false).is_some()))
        .sync_create()
        .build();
    folder
        .bind_property("is-unread-muted", &badge, "css-classes")
        .transform_to(|_, is_muted: bool| Some(badge_classes(is_muted)))
        .sync_create()
        .build();
    badge
}

fn badge_classes(is_muted: bool) -> glib::StrV {
    let mut classes = vec!["chat-badge", "numeric"];
    if is_muted {
        classes.push("muted");
    }
    classes.into()
}
