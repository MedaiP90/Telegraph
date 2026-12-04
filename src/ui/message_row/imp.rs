// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphMessageRow`.

use std::cell::{Cell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{CompositeTemplate, gdk, glib, graphene};
use telegraph_core::is_selectable;

use super::content::{AvatarSlot, RowContent, service_line};
use super::reply_gestures::{ReplySwipe, has_own_click, is_mouse_double_click};
use super::side_layout::SideLayout;
use crate::session::{Chat, Message, Session};
use crate::ui::avatar::TelegraphAvatar;
use crate::ui::date_separator::TelegraphDateSeparator;
use crate::ui::message_bubble::TelegraphMessageBubble;
use crate::ui::selection_bar::MessageSelection;
use crate::ui::service_message_row::TelegraphServiceMessageRow;
use crate::ui::sponsored_message_row::TelegraphSponsoredMessageRow;
use crate::ui::unread_separator_row::TelegraphUnreadSeparatorRow;

#[derive(Clone, Debug)]
struct Binding {
    session: Session,
    chat: Chat,
    message: Message,
    selection: MessageSelection,
}

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphMessageRow)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/message_row.ui")]
pub struct TelegraphMessageRow {
    #[template_child]
    date_separator: TemplateChild<TelegraphDateSeparator>,
    #[template_child]
    unread_separator: TemplateChild<TelegraphUnreadSeparatorRow>,
    #[template_child]
    message_line: TemplateChild<gtk::Box>,
    #[template_child]
    check: TemplateChild<gtk::CheckButton>,
    #[template_child]
    service: TemplateChild<TelegraphServiceMessageRow>,
    #[template_child]
    avatar_column: TemplateChild<gtk::Box>,
    #[template_child]
    avatar: TemplateChild<TelegraphAvatar>,
    #[template_child]
    pub(super) bubble: TemplateChild<TelegraphMessageBubble>,
    #[template_child]
    reply_icon: TemplateChild<gtk::Image>,
    #[template_child]
    pub(super) message_area: TemplateChild<gtk::Box>,
    #[template_child]
    sponsored_slot: TemplateChild<adw::Bin>,
    /// What a screen reader reads for the row.
    #[property(get)]
    accessible_text: RefCell<String>,
    bound: RefCell<Option<Binding>>,
    /// The current press already toggled the message, so its release must not.
    is_press_used: Cell<bool>,
    swipe: ReplySwipe,
    /// Handlers on the message, its chat, and its sender.
    handlers: RefCell<Vec<(glib::Object, glib::SignalHandlerId)>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphMessageRow {
    const NAME: &'static str = "TelegraphMessageRow";
    type Type = super::TelegraphMessageRow;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphAvatar::ensure_type();
        TelegraphMessageBubble::ensure_type();
        SideLayout::ensure_type();
        TelegraphDateSeparator::ensure_type();
        TelegraphUnreadSeparatorRow::ensure_type();
        TelegraphServiceMessageRow::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action("message.reveal-spoilers", None, |row, _, _| {
            row.imp().reveal_spoilers();
        });
        klass.install_action(
            "message.set-quote-expanded",
            Some(glib::VariantTy::new("(ub)").expect("the type string is valid")),
            |row, _, parameter| {
                if let Some((index, expanded)) = parameter.and_then(glib::Variant::get) {
                    row.imp().set_quote_expanded(index, expanded);
                }
            },
        );
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphMessageRow {
    fn dispose(&self) {
        // The message lives longer than the widget.
        self.unbind();
    }
}

impl WidgetImpl for TelegraphMessageRow {}
impl BinImpl for TelegraphMessageRow {}

#[gtk::template_callbacks]
impl TelegraphMessageRow {
    /// Ctrl+click starts the selection mode or toggles the message. A double click
    /// answers it.
    #[template_callback]
    fn on_pressed(&self, n_press: i32, x: f64, y: f64, gesture: &gtk::GestureClick) {
        if is_mouse_double_click(n_press, gesture) {
            self.reply_at(x, y);
        }
        let is_used = holds_control(gesture) && self.toggle_at(x, y);
        self.is_press_used.set(is_used);
        if is_used {
            gesture.set_state(gtk::EventSequenceState::Claimed);
        }
    }

    /// A click toggles the message in the selection mode. A scroll cancels the gesture,
    /// so it does not come here.
    #[template_callback]
    fn on_released(&self, _n_press: i32, x: f64, y: f64) {
        if !self.is_press_used.get() && self.is_selecting() {
            self.toggle_at(x, y);
        }
    }

    #[template_callback]
    fn on_drag_begin(&self, x: f64, y: f64, gesture: &gtk::GestureDrag) {
        self.reset_swipe();
        let message = self
            .selectable_message_at(x, y)
            .filter(|_| !self.is_selecting());
        match message {
            Some(message) => self.swipe.press(message.id()),
            None => {
                gesture.set_state(gtk::EventSequenceState::Denied);
            }
        }
    }

    #[template_callback]
    fn on_drag_update(&self, x: f64, y: f64, gesture: &gtk::GestureDrag) {
        let is_rtl = self.obj().direction() == gtk::TextDirection::Rtl;
        if let Some(state) = self.swipe.drag_to(x, y, is_rtl) {
            gesture.set_state(state);
        }
        self.show_swipe();
    }

    #[template_callback]
    fn on_drag_end(&self, _x: f64, _y: f64) {
        if let Some(message_id) = self.swipe.release() {
            self.reply_to(message_id);
        }
        self.show_swipe();
    }

    /// A scroll or a second finger stops the swipe.
    #[template_callback]
    fn on_drag_cancel(&self) {
        self.reset_swipe();
    }

    #[template_callback]
    fn on_secondary_click(&self, _n_press: i32, x: f64, y: f64, gesture: &gtk::GestureClick) {
        if self.open_menu(x, y) {
            gesture.set_state(gtk::EventSequenceState::Claimed);
        }
    }

    #[template_callback]
    fn on_long_press(&self, x: f64, y: f64, gesture: &gtk::GestureLongPress) {
        if self.open_menu(x, y) {
            // The release must not open a link.
            gesture.set_state(gtk::EventSequenceState::Claimed);
        }
    }

    /// Returns the message at the point, if the user can select it. The separators and
    /// the sponsored message of the row are not part of it.
    fn selectable_message_at(&self, x: f64, y: f64) -> Option<Message> {
        #[expect(clippy::cast_possible_truncation, reason = "a point of a widget")]
        let point = graphene::Point::new(x as f32, y as f32);
        let area = self.message_area.compute_bounds(&*self.obj())?;
        self.bound_message()
            .filter(|message| area.contains_point(&point) && is_selectable(&message.data()))
    }

    fn toggle_at(&self, x: f64, y: f64) -> bool {
        self.selectable_message_at(x, y)
            .is_some_and(|message| self.activate("message.select", &message.id().to_variant()))
    }

    fn open_menu(&self, x: f64, y: f64) -> bool {
        !self.is_selecting()
            && self.selectable_message_at(x, y).is_some_and(|message| {
                self.activate("chat.show-message-menu", &(message.id(), x, y).to_variant())
            })
    }

    /// Answers the message at the point, if the click is free there.
    fn reply_at(&self, x: f64, y: f64) {
        if self.is_selecting() || has_own_click(&*self.obj(), x, y) {
            return;
        }
        if let Some(message) = self.selectable_message_at(x, y) {
            self.reply_to(message.id());
        }
    }

    fn reply_to(&self, message_id: i64) {
        self.activate("message.reply", &message_id.to_variant());
    }

    /// Shows the icon as far as the swipe is.
    fn show_swipe(&self) {
        let progress = self.swipe.progress();
        self.reply_icon.set_visible(progress.is_some());
        self.reply_icon.set_opacity(progress.unwrap_or_default());
    }

    fn reset_swipe(&self) {
        self.swipe.cancel();
        self.show_swipe();
    }

    /// Returns `false` if no ancestor has the action.
    fn activate(&self, action: &str, target: &glib::Variant) -> bool {
        self.obj()
            .activate_action(action, Some(target))
            .inspect_err(|error| tracing::debug!("cannot activate {action}: {error}"))
            .is_ok()
    }

    fn is_selecting(&self) -> bool {
        self.bound
            .borrow()
            .as_ref()
            .is_some_and(|binding| !binding.selection.is_empty())
    }

    pub(super) fn bind(
        &self,
        session: &Session,
        chat: &Chat,
        message: &Message,
        selection: &MessageSelection,
    ) {
        self.unbind();
        self.bound.replace(Some(Binding {
            session: session.clone(),
            chat: chat.clone(),
            message: message.clone(),
            selection: selection.clone(),
        }));
        self.avatar.set_session(Some(session));
        self.watch(chat, message);
        self.refresh();
    }

    pub(super) fn unbind(&self) {
        for (object, handler) in self.handlers.take() {
            object.disconnect(handler);
        }
        // The next message must not get the swipe.
        self.reset_swipe();
        // The avatar stops its watches too.
        self.avatar.set_item(None::<glib::Object>);
        self.bound.replace(None);
    }

    fn reveal_spoilers(&self) {
        if let Some(message) = self.bound_message() {
            message.set_spoilers_revealed(true);
        }
    }

    fn set_quote_expanded(&self, index: u32, expanded: bool) {
        let (Some(message), Some(bit)) = (self.bound_message(), 1_u64.checked_shl(index)) else {
            return;
        };
        let others = message.expanded_quotes() & !bit;
        message.set_expanded_quotes(if expanded { others | bit } else { others });
    }

    /// Returns a copy: the handlers of the message borrow the binding again.
    pub(super) fn bound_message(&self) -> Option<Message> {
        self.bound.borrow().as_ref().map(|b| b.message.clone())
    }

    fn watch(&self, chat: &Chat, message: &Message) {
        let mut handlers = vec![
            self.watch_object(message.upcast_ref(), None),
            self.watch_object(chat.upcast_ref(), Some("last-read-outbox-id")),
            self.watch_object(chat.upcast_ref(), Some("has-protected-content")),
        ];
        // The name and the color of the sender can change.
        if let Some(sender) = message.sender() {
            handlers.push(self.watch_object(&sender, None));
        }
        self.handlers.replace(handlers);
    }

    /// Shows the row again when the property (or any property) of the object changes.
    fn watch_object(
        &self,
        object: &glib::Object,
        property: Option<&str>,
    ) -> (glib::Object, glib::SignalHandlerId) {
        let row = self.obj().downgrade();
        let handler = object.connect_notify_local(property, move |_, _| {
            if let Some(row) = row.upgrade() {
                row.imp().refresh();
            }
        });
        (object.clone(), handler)
    }

    /// Shows the current values of the bound message.
    pub(super) fn refresh(&self) {
        let Some(binding) = self.bound.borrow().clone() else {
            return;
        };
        self.show_highlight(binding.message.is_highlighted());
        let mut labels = self.show_separators(&binding.message);
        let service = service_line(&binding.session, &binding.chat, &binding.message);
        self.message_line.set_visible(service.is_none());
        self.service.set_visible(service.is_some());
        labels.push(match service {
            Some(text) => self.show_service(text),
            None => self.show_bubble(&binding),
        });
        labels.extend(self.show_selection(&binding));
        labels.extend(self.show_sponsored(&binding));
        self.accessible_text.replace(labels.join(", "));
        self.obj().notify_accessible_text();
    }

    /// Shows the check mark in the selection mode. Returns what a screen reader reads
    /// for it.
    fn show_selection(&self, binding: &Binding) -> Option<String> {
        let is_selecting = !binding.selection.is_empty();
        let is_selected = binding.selection.contains(binding.message.id());
        // The content must not take the clicks that select.
        self.message_area.set_can_target(!is_selecting);
        self.check
            .set_visible(is_selecting && is_selectable(&binding.message.data()));
        self.check.set_active(is_selected);
        is_selected.then(|| gettext("selected"))
    }

    /// Shows the sponsored message below the row, if there is one. Returns what a
    /// screen reader reads for it.
    fn show_sponsored(&self, binding: &Binding) -> Option<String> {
        let sponsored = binding.message.sponsored();
        self.sponsored_slot.set_visible(sponsored.is_some());
        let sponsored = sponsored?;
        let row = self
            .sponsored_slot
            .child()
            .and_downcast::<TelegraphSponsoredMessageRow>()
            .unwrap_or_else(|| {
                let row: TelegraphSponsoredMessageRow = glib::Object::new();
                self.sponsored_slot.set_child(Some(&row));
                row
            });
        Some(row.show(&binding.session, binding.chat.id(), &sponsored.0))
    }

    /// Returns the ID and the text widget of the shown sponsored message.
    pub(super) fn sponsored_text(&self) -> Option<(i64, gtk::Widget)> {
        if !self.sponsored_slot.is_visible() {
            return None;
        }
        self.sponsored_slot
            .child()
            .and_downcast::<TelegraphSponsoredMessageRow>()?
            .text_area()
    }

    /// Marks the target of a jump.
    fn show_highlight(&self, is_highlighted: bool) {
        for widget in [
            self.bubble.upcast_ref::<gtk::Widget>(),
            self.service.upcast_ref(),
        ] {
            if is_highlighted {
                widget.add_css_class("highlighted");
            } else {
                widget.remove_css_class("highlighted");
            }
        }
    }

    /// Returns the texts of the visible separators.
    fn show_separators(&self, message: &Message) -> Vec<String> {
        let mut labels = Vec::new();
        self.date_separator.set_visible(message.starts_day());
        if message.starts_day() {
            labels.push(self.date_separator.set_date(message.date()));
        }
        self.unread_separator.set_visible(message.starts_unread());
        if message.starts_unread() {
            labels.push(gettext("Unread Messages"));
        }
        labels
    }

    /// Returns what a screen reader reads for the service message.
    fn show_service(&self, text: String) -> String {
        self.service.set_text(&text);
        // The widget can come from a message with an avatar.
        self.avatar.set_item(None::<glib::Object>);
        self.obj().add_css_class("starts-group");
        text
    }

    /// Returns what a screen reader reads for the message.
    fn show_bubble(&self, binding: &Binding) -> String {
        let session = &binding.session;
        let content = RowContent::of(&binding.chat, &binding.message, session.my_id(), &|id| {
            session.peer(id)
        });
        self.show_avatar(content.avatar, &binding.message);
        self.show_side(&content);
        self.bubble.show_content(&content.bubble);
        self.bubble.show_preview_photo(session);
        let label = content.accessible_label();
        self.bubble
            .update_property(&[gtk::accessible::Property::Label(&label)]);
        label
    }

    fn show_avatar(&self, slot: AvatarSlot, message: &Message) {
        self.avatar_column.set_visible(slot != AvatarSlot::None);
        let is_shown = slot == AvatarSlot::Avatar;
        self.avatar.set_visible(is_shown);
        self.avatar.set_item(message.sender().filter(|_| is_shown));
    }

    /// The side layout of the bubble reads its `halign`.
    fn show_side(&self, content: &RowContent) {
        self.bubble.set_halign(if content.bubble.is_outgoing {
            gtk::Align::End
        } else {
            gtk::Align::Start
        });
        // A new group has more space above it.
        if content.bubble.group.starts_group() {
            self.obj().add_css_class("starts-group");
        } else {
            self.obj().remove_css_class("starts-group");
        }
    }
}

fn holds_control(gesture: &gtk::GestureClick) -> bool {
    gesture
        .current_event_state()
        .contains(gdk::ModifierType::CONTROL_MASK)
}
