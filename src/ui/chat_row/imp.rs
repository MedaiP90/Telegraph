// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphChatRow`.

use std::cell::{Cell, OnceCell, RefCell};
use std::marker::PhantomData;

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gdk, gio, glib};
use telegraph_core::ChatListId;

use super::content::{Delivery, Prefix, RowContent, sources};
use crate::session::{Chat, Session};
use crate::ui::avatar::TelegraphAvatar;

/// Chat properties that change what the row shows.
const WATCHED_CHAT_PROPERTIES: [&str; 11] = [
    "title",
    "last-message",
    "draft",
    "unread-count",
    "unread-mention-count",
    "unread-reaction-count",
    "last-read-outbox-id",
    "is-marked-as-unread",
    "is-muted",
    "positions",
    "action-text",
];

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphChatRow)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/chat_row.ui")]
pub struct TelegraphChatRow {
    #[template_child]
    avatar: TemplateChild<TelegraphAvatar>,
    #[template_child]
    title_label: TemplateChild<gtk::Label>,
    #[template_child]
    verified_icon: TemplateChild<gtk::Image>,
    #[template_child]
    premium_icon: TemplateChild<gtk::Image>,
    #[template_child]
    scam_label: TemplateChild<gtk::Label>,
    #[template_child]
    fake_label: TemplateChild<gtk::Label>,
    #[template_child]
    muted_icon: TemplateChild<gtk::Image>,
    #[template_child]
    delivery_icon: TemplateChild<gtk::Image>,
    #[template_child]
    time_label: TemplateChild<gtk::Label>,
    #[template_child]
    prefix_label: TemplateChild<gtk::Label>,
    #[template_child]
    preview_label: TemplateChild<gtk::Label>,
    #[template_child]
    action_box: TemplateChild<gtk::Box>,
    #[template_child]
    action_label: TemplateChild<gtk::Label>,
    #[template_child]
    mention_badge: TemplateChild<gtk::Label>,
    #[template_child]
    reaction_badge: TemplateChild<gtk::Image>,
    #[template_child]
    unread_badge: TemplateChild<gtk::Label>,
    #[template_child]
    pin_icon: TemplateChild<gtk::Image>,
    /// Width and height of the avatar in pixels.
    #[property(get = Self::avatar_size, set = Self::set_avatar_size)]
    avatar_size: PhantomData<i32>,
    /// What a screen reader reads for the row.
    #[property(get)]
    accessible_text: RefCell<String>,
    /// The list that shows the row. `TelegraphChatRow::new` sets it.
    pub(super) list: Cell<Option<ChatListId>>,
    /// Number of the current day. A new day changes how the times show.
    #[property(set = Self::set_today)]
    today: PhantomData<i32>,
    bound: RefCell<Option<(Session, Chat)>>,
    chat_watches: RefCell<Vec<gtk::ExpressionWatch>>,
    /// Watches of the users and groups that the row shows.
    source_watches: RefCell<Vec<gtk::ExpressionWatch>>,
    /// Made on first use. It is a child of the row.
    menu: OnceCell<gtk::PopoverMenu>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphChatRow {
    const NAME: &'static str = "TelegraphChatRow";
    type Type = super::TelegraphChatRow;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphAvatar::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphChatRow {
    fn dispose(&self) {
        // The chat lives longer than the widget.
        self.unbind();
        if let Some(menu) = self.menu.get() {
            menu.unparent();
        }
    }
}

impl WidgetImpl for TelegraphChatRow {}
impl BinImpl for TelegraphChatRow {}

#[gtk::template_callbacks]
impl TelegraphChatRow {
    #[template_callback]
    fn on_secondary_click(&self, _n_press: i32, x: f64, y: f64) {
        self.popup_menu(Some((x, y)));
    }

    #[template_callback]
    fn on_long_press(&self, x: f64, y: f64, gesture: &gtk::GestureLongPress) {
        // The release must not select the chat.
        gesture.set_state(gtk::EventSequenceState::Claimed);
        self.popup_menu(Some((x, y)));
    }

    /// Opens the menu of the bound chat at the point. Without a point, below the row.
    pub(super) fn popup_menu(&self, point: Option<(f64, f64)>) {
        let (Some((_, chat)), Some(list)) = (self.bound.borrow().clone(), self.list.get()) else {
            return;
        };
        let Some(model) = menu_model(list, chat.id()) else {
            return;
        };
        let menu = self.menu.get_or_init(|| {
            let menu = gtk::PopoverMenu::from_model(None::<&gio::MenuModel>);
            menu.set_has_arrow(false);
            menu.set_halign(gtk::Align::Start);
            menu.set_parent(&*self.obj());
            menu
        });
        menu.set_menu_model(Some(&model));
        // The point is inside the row, so it fits in `i32`.
        #[expect(clippy::cast_possible_truncation, reason = "a point of a widget")]
        let target = point.map(|(x, y)| gdk::Rectangle::new(x as i32, y as i32, 1, 1));
        menu.set_pointing_to(target.as_ref());
        menu.popup();
    }
    pub(super) fn bind(&self, session: &Session, chat: &Chat) {
        self.unbind();
        self.bound.replace(Some((session.clone(), chat.clone())));
        self.avatar.set_session(Some(session));
        self.avatar
            .set_item(Some(chat.upcast_ref::<glib::Object>()));
        self.watch_chat(chat);
        self.watch_sources();
        self.refresh();
    }

    pub(super) fn unbind(&self) {
        // The menu is about the old chat.
        if let Some(menu) = self.menu.get() {
            menu.popdown();
        }
        unwatch(self.chat_watches.take());
        unwatch(self.source_watches.take());
        // The avatar stops its watches too.
        self.avatar.set_item(None::<glib::Object>);
        self.bound.replace(None);
    }

    fn watch_chat(&self, chat: &Chat) {
        let watches = WATCHED_CHAT_PROPERTIES
            .iter()
            .map(|&name| {
                self.watch_property(chat.upcast_ref(), name, move |row| {
                    // The new message can have another sender.
                    if name == "last-message" {
                        row.watch_sources();
                    }
                    row.refresh();
                })
            })
            .collect();
        self.chat_watches.replace(watches);
    }

    fn watch_sources(&self) {
        unwatch(self.source_watches.take());
        let Some((session, chat)) = self.bound.borrow().clone() else {
            return;
        };
        let mut watches = Vec::new();
        for (object, names) in sources(&chat, &session) {
            // A group has fewer marks than a user.
            let known = names
                .iter()
                .filter(|name| object.find_property(name).is_some());
            watches.extend(known.map(|name| self.watch_property(&object, name, Self::refresh)));
        }
        self.source_watches.replace(watches);
    }

    fn watch_property(
        &self,
        object: &glib::Object,
        name: &str,
        on_change: impl Fn(&Self) + 'static,
    ) -> gtk::ExpressionWatch {
        let row = self.obj().downgrade();
        // `property_expression` would look for the property on the static type, `GObject`.
        let source = gtk::ObjectExpression::new(object);
        gtk::PropertyExpression::new(object.type_(), Some(source), name).watch(
            glib::Object::NONE,
            move || {
                if let Some(row) = row.upgrade() {
                    on_change(row.imp());
                }
            },
        )
    }

    /// Shows the current values of the bound chat.
    fn refresh(&self) {
        let Some((session, chat)) = self.bound.borrow().clone() else {
            return;
        };
        let (Some(list), Ok(now)) = (self.list.get(), glib::DateTime::now_local()) else {
            return;
        };
        let content = RowContent::of(&chat, &session, list, &now);
        self.show_title_line(&content);
        self.show_preview_line(&content);
        self.accessible_text.replace(content.accessible_label());
        self.obj().notify_accessible_text();
    }

    fn show_title_line(&self, content: &RowContent) {
        self.title_label.set_label(&content.title);
        self.verified_icon.set_visible(content.marks.verified);
        self.premium_icon.set_visible(content.marks.premium);
        self.scam_label.set_visible(content.marks.scam);
        self.fake_label.set_visible(content.marks.fake);
        self.muted_icon.set_visible(content.muted);
        self.time_label.set_label(&content.time);
        self.show_delivery(content.delivery);
    }

    fn show_delivery(&self, delivery: Option<Delivery>) {
        self.delivery_icon.set_visible(delivery.is_some());
        let Some(delivery) = delivery else {
            return;
        };
        let (icon, description) = match delivery {
            Delivery::Pending => ("document-open-recent-symbolic", gettext("Sending")),
            Delivery::Failed => ("dialog-error-symbolic", gettext("Not sent")),
            Delivery::Sent => ("object-select-symbolic", gettext("Sent")),
            Delivery::Read => ("check-double-symbolic", gettext("Read")),
        };
        self.delivery_icon.set_icon_name(Some(icon));
        self.delivery_icon.set_tooltip_text(Some(&description));
        set_css_class(&*self.delivery_icon, "error", delivery == Delivery::Failed);
    }

    fn show_preview_line(&self, content: &RowContent) {
        let prefix = content.prefix.as_ref();
        let has_action = !content.action.is_empty();
        self.action_box.set_visible(has_action);
        self.action_label.set_label(&content.action);
        self.preview_label.set_visible(!has_action);
        self.prefix_label
            .set_visible(prefix.is_some() && !has_action);
        self.prefix_label
            .set_label(&prefix.map_or_else(String::new, Prefix::text));
        set_css_class(&*self.prefix_label, "error", prefix == Some(&Prefix::Draft));
        self.preview_label.set_label(&content.preview);
        self.mention_badge.set_visible(content.mention);
        self.reaction_badge.set_visible(content.reaction);
        self.unread_badge.set_visible(content.unread.is_some());
        self.unread_badge
            .set_label(content.unread.as_deref().unwrap_or_default());
        set_css_class(&*self.unread_badge, "muted", content.muted);
        self.pin_icon.set_visible(content.pinned);
    }

    fn avatar_size(&self) -> i32 {
        self.avatar.size()
    }

    fn set_avatar_size(&self, size: i32) {
        self.avatar.set_size(size);
    }

    fn set_today(&self, _day: i32) {
        self.refresh();
    }
}

/// Returns the menu of a chat in the list. The sidebar has the `chat` actions.
fn menu_model(list: ChatListId, chat_id: i64) -> Option<gio::Menu> {
    let (label, action) = match list {
        ChatListId::Main => (gettext("_Archive"), "chat.archive"),
        ChatListId::Archive => (gettext("_Unarchive"), "chat.unarchive"),
        // M2-09 gives the folders their menu.
        ChatListId::Folder(_) => return None,
    };
    let item = gio::MenuItem::new(Some(&label), None);
    item.set_action_and_target_value(Some(action), Some(&chat_id.to_variant()));
    let menu = gio::Menu::new();
    menu.append_item(&item);
    Some(menu)
}

fn unwatch(watches: Vec<gtk::ExpressionWatch>) {
    for watch in watches {
        watch.unwatch();
    }
}

fn set_css_class(widget: &impl IsA<gtk::Widget>, class: &str, is_set: bool) {
    if is_set {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}
