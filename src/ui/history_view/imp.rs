// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphHistoryView`.

use std::cell::{Cell, OnceCell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::ngettext;
use gtk::{CompositeTemplate, gdk, gio, glib, graphene};
use telegraph_core::{is_selectable, menu_items};

use super::scroll::{
    ScrollState, ScrollTracker, Target, VIEWED_FRACTION, Viewport, WHOLE_FRACTION, is_near_end,
    is_near_start, visible_fraction,
};
use crate::session::{Chat, ConnectionState, Message, MessageHistory, Session};
use crate::ui::chat_row::unread_badge;
use crate::ui::message_menu::menu_model;
use crate::ui::message_row::TelegraphMessageRow;
use crate::ui::request::run_on_runtime;
use crate::ui::selection_bar::MessageSelection;

/// Duration of the animated jump to the bottom, in milliseconds.
const JUMP_ANIMATION_MS: u32 = 250;
/// A jump target goes this part of the view height below the top.
const TARGET_PLACE: f64 = 1.0 / 3.0;

#[derive(Clone, Debug)]
struct Shown {
    session: Session,
    chat: Chat,
    history: MessageHistory,
}

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/history_view.ui")]
pub struct TelegraphHistoryView {
    #[template_child]
    scrolled_window: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    list_view: TemplateChild<gtk::ListView>,
    #[template_child]
    selection: TemplateChild<gtk::NoSelection>,
    #[template_child]
    jump_overlay: TemplateChild<gtk::Overlay>,
    #[template_child]
    jump_button: TemplateChild<gtk::Button>,
    #[template_child]
    unread_label: TemplateChild<gtk::Label>,
    shown: RefCell<Option<Shown>>,
    unread_handler: RefCell<Option<glib::SignalHandlerId>>,
    connection_handler: RefCell<Option<glib::SignalHandlerId>>,
    /// The window of the view and its `is-active` handler, while the view is realized.
    focus_handler: RefCell<Option<(gtk::Window, glib::SignalHandlerId)>>,
    tracker: RefCell<ScrollTracker>,
    /// Where the view goes when the messages are there.
    target: Cell<Option<Target>>,
    is_update_queued: Cell<bool>,
    /// The last message that the keyboard chose to answer.
    reply_mark: Cell<i64>,
    pub(super) message_selection: MessageSelection,
    /// The menu of a message. The view owns it, because rows move to other messages.
    menu: OnceCell<gtk::PopoverMenu>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphHistoryView {
    const NAME: &'static str = "TelegraphHistoryView";
    type Type = super::TelegraphHistoryView;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphMessageRow::ensure_type();
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action(
            "chat.jump-to-message",
            Some(glib::VariantTy::INT64),
            |view, _, parameter| {
                if let Some(message_id) = parameter.and_then(glib::Variant::get::<i64>) {
                    view.imp().jump_to(message_id);
                }
            },
        );
        klass.install_action(
            "chat.show-message-menu",
            Some(glib::VariantTy::new("(xdd)").expect("the type string is valid")),
            |view, _, parameter| {
                if let Some((message_id, x, y)) = parameter.and_then(glib::Variant::get) {
                    view.imp().show_message_menu(message_id, Some((x, y)));
                }
            },
        );
        klass.install_action("chat.jump-to-bottom", None, |view, _, _| {
            view.imp().jump_to_bottom();
        });
        klass.install_action("chat.page-up", None, |view, _, _| {
            view.imp().scroll_pages(-1.0);
        });
        klass.install_action("chat.page-down", None, |view, _, _| {
            view.imp().scroll_pages(1.0);
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphHistoryView {
    fn constructed(&self) {
        self.parent_constructed();
        let adjustment = self.scrolled_window.vadjustment();
        let view = self.obj().downgrade();
        let on_scroll = move || {
            if let Some(view) = view.upgrade() {
                view.imp().queue_update();
            }
        };
        adjustment.connect_value_changed(glib::clone!(
            #[strong]
            on_scroll,
            move |_| on_scroll()
        ));
        adjustment.connect_changed(move |_| on_scroll());
        // The composer or an on-screen keyboard can make the view lower. A view at the
        // bottom must then stay there.
        let view = self.obj().downgrade();
        adjustment.connect_page_size_notify(move |_| {
            if let Some(view) = view.upgrade() {
                view.imp().follow();
            }
        });
        let view = self.obj().downgrade();
        self.message_selection.connect_changed(move |_| {
            if let Some(view) = view.upgrade() {
                view.imp().refresh_rows();
            }
        });
    }

    fn dispose(&self) {
        // The chat lives longer than the widget.
        self.close();
        if let Some(menu) = self.menu.get() {
            menu.unparent();
        }
    }
}

impl WidgetImpl for TelegraphHistoryView {
    fn realize(&self) {
        self.parent_realize();
        self.watch_focus();
    }

    fn unrealize(&self) {
        if let Some((window, handler)) = self.focus_handler.take() {
            window.disconnect(handler);
        }
        self.parent_unrealize();
    }

    /// A narrow window shows the page again: its rows are now visible.
    fn map(&self) {
        self.parent_map();
        self.queue_update();
    }
}
impl BinImpl for TelegraphHistoryView {}

#[gtk::template_callbacks]
impl TelegraphHistoryView {
    #[template_callback]
    #[expect(clippy::unused_self, reason = "a template callback")]
    fn on_row_setup(&self, item: &gtk::ListItem) {
        item.set_activatable(false);
        item.set_selectable(false);
        let row: TelegraphMessageRow = glib::Object::new();
        row.bind_property("accessible-text", item, "accessible-label")
            .build();
        item.set_child(Some(&row));
    }

    #[template_callback]
    fn on_row_bind(&self, item: &gtk::ListItem) {
        let (Some(shown), Some(message), Some(row)) = (
            self.shown(),
            item.item().and_downcast::<Message>(),
            item.child().and_downcast::<TelegraphMessageRow>(),
        ) else {
            return;
        };
        shown.history.load_replied(shown.session.client(), &message);
        row.bind(
            &shown.session,
            &shown.chat,
            &message,
            &self.message_selection,
        );
    }

    #[template_callback]
    #[expect(clippy::unused_self, reason = "a template callback")]
    fn on_row_unbind(&self, item: &gtk::ListItem) {
        if let Some(row) = item.child().and_downcast::<TelegraphMessageRow>() {
            row.unbind();
        }
    }

    #[template_callback]
    fn on_items_changed(&self, _position: u32, _removed: u32, added: u32) {
        match self.target.get() {
            // The first messages of the end show at once (D-024).
            Some(Target::Bottom) if self.selection.n_items() > 0 => self.reach_target(),
            None if added > 0 => self.follow(),
            // Other targets wait for the whole page.
            Some(_) | None => {}
        }
        self.queue_update();
    }

    /// Opens the menu with the `Menu` key or Shift+F10, and deletes with `Delete`. In the
    /// selection mode, Space and Enter toggle the focused message.
    #[template_callback]
    fn on_key_pressed(
        &self,
        key: gdk::Key,
        _code: u32,
        modifiers: gdk::ModifierType,
    ) -> glib::Propagation {
        let Some((message, is_row_focused)) = self.focused_message() else {
            return glib::Propagation::Proceed;
        };
        let is_menu_key = key == gdk::Key::Menu
            || (key == gdk::Key::F10 && modifiers.contains(gdk::ModifierType::SHIFT_MASK));
        if is_menu_key {
            self.show_message_menu(message.id(), None);
        } else if key == gdk::Key::Delete
            // In the selection mode, the shortcut of the view deletes the selection.
            && self.message_selection.is_empty()
            && is_selectable(&message.data())
        {
            let target = message.id().to_variant();
            if let Err(error) = self.obj().activate_action("message.delete", Some(&target)) {
                tracing::debug!("cannot delete the message: {error}");
            }
        } else if is_row_focused
            && !self.message_selection.is_empty()
            && matches!(key, gdk::Key::space | gdk::Key::Return | gdk::Key::KP_Enter)
        {
            if is_selectable(&message.data()) {
                self.message_selection.toggle(&message);
            }
        } else {
            return glib::Propagation::Proceed;
        }
        glib::Propagation::Stop
    }

    /// Returns the message that has the focus. `true` if the list item itself has it.
    fn focused_message(&self) -> Option<(Message, bool)> {
        let focus = gtk::prelude::RootExt::focus(&self.window()?)?;
        if let Some(row) = focus.first_child().and_downcast::<TelegraphMessageRow>() {
            return row.message().map(|message| (message, true));
        }
        let row = focus
            .ancestor(TelegraphMessageRow::static_type())
            .and_downcast::<TelegraphMessageRow>()?;
        row.message().map(|message| (message, false))
    }

    pub(super) fn row_of(&self, message_id: i64) -> Option<TelegraphMessageRow> {
        self.rows()
            .find(|(_, message)| message.id() == message_id)
            .map(|(row, _)| row)
    }

    fn refresh_rows(&self) {
        for (row, _) in self.rows() {
            row.refresh();
        }
    }

    /// Asks `TDLib` what applies to the message, then opens its menu at the point of the
    /// row. Without a point, at the message.
    fn show_message_menu(&self, message_id: i64, point: Option<(f64, f64)>) {
        let Some(shown) = self.shown() else {
            return;
        };
        let Some(message) = shown.history.message(message_id) else {
            return;
        };
        if !self.message_selection.is_empty() || !is_selectable(&message.data()) {
            return;
        }
        let client = shown.session.client();
        let chat_id = shown.chat.id();
        let request = async move { client.message_properties(chat_id, message_id).await };
        let view = self.obj().downgrade();
        glib::spawn_future_local(async move {
            let result = run_on_runtime(request).await;
            let Some(view) = view.upgrade() else {
                return;
            };
            let imp = view.imp();
            // The view can show another chat now.
            if imp.shown().map(|now| now.history) != Some(shown.history) {
                return;
            }
            match result {
                Ok(properties) => {
                    let items = menu_items(&properties, &message.data());
                    imp.popup_menu(menu_model(&items, message_id), message_id, point);
                }
                Err(failure) => {
                    let toast = failure.message.to_variant();
                    if let Err(error) = view.activate_action("chat.show-toast", Some(&toast)) {
                        tracing::debug!("cannot show the toast: {error}");
                    }
                }
            }
        });
    }

    fn popup_menu(&self, model: Option<gio::Menu>, message_id: i64, point: Option<(f64, f64)>) {
        // The row can be gone after the request.
        let (Some(model), Some(row)) = (model, self.row_of(message_id)) else {
            return;
        };
        let view = self.obj();
        let area = match point {
            #[expect(clippy::cast_possible_truncation, reason = "a point of a widget")]
            Some((x, y)) => row
                .compute_point(&*view, &graphene::Point::new(x as f32, y as f32))
                .map(|place| graphene::Rect::new(place.x(), place.y(), 1.0, 1.0)),
            None => row.message_area().compute_bounds(&*view),
        };
        let Some(area) = area else {
            return;
        };
        let menu = self.menu.get_or_init(|| {
            let menu = gtk::PopoverMenu::from_model(None::<&gio::MenuModel>);
            menu.set_has_arrow(false);
            menu.set_halign(gtk::Align::Start);
            menu.set_parent(&*view);
            menu
        });
        menu.set_menu_model(Some(&model));
        #[expect(clippy::cast_possible_truncation, reason = "a place in a widget")]
        let target = gdk::Rectangle::new(
            area.x() as i32,
            area.y() as i32,
            area.width() as i32,
            area.height() as i32,
        );
        menu.set_pointing_to(Some(&target));
        menu.popup();
    }

    pub(super) fn set_chat(&self, chat: Option<(&Session, &Chat)>) {
        self.close();
        let Some((session, chat)) = chat else {
            return;
        };
        let Some(history) = session.message_history(chat.id()) else {
            return;
        };
        history.open_chat(session.client());
        self.watch(session, chat, &history);
        // The rows need `shown` as soon as the list has the model.
        self.shown.replace(Some(Shown {
            session: session.clone(),
            chat: chat.clone(),
            history: history.clone(),
        }));
        self.selection
            .set_model(Some(history.upcast_ref::<gio::ListModel>()));
        self.show_unread_count();
        self.open(Target::of_opened_chat(
            chat.unread_count(),
            chat.last_read_inbox_id(),
        ));
    }

    fn close(&self) {
        self.target.set(None);
        self.tracker.borrow_mut().load();
        self.jump_overlay.set_visible(false);
        self.selection.set_model(None::<&gio::ListModel>);
        self.message_selection.clear();
        if let Some(menu) = self.menu.get() {
            menu.popdown();
        }
        let Some(shown) = self.shown.take() else {
            return;
        };
        if let Some(handler) = self.unread_handler.take() {
            shown.chat.disconnect(handler);
        }
        if let Some(handler) = self.connection_handler.take() {
            shown.session.disconnect(handler);
        }
        shown.history.close_chat();
    }

    /// Checks the visible rows again when the window becomes active.
    fn watch_focus(&self) {
        let Some(window) = self.window() else {
            return;
        };
        let view = self.obj().downgrade();
        let handler = window.connect_is_active_notify(move |_| {
            if let Some(view) = view.upgrade() {
                view.imp().queue_update();
            }
        });
        self.focus_handler.replace(Some((window, handler)));
    }

    fn window(&self) -> Option<gtk::Window> {
        self.obj().root().and_downcast()
    }

    /// The handlers of the history end with it. The others need a disconnect.
    fn watch(&self, session: &Session, chat: &Chat, history: &MessageHistory) {
        let view = self.obj().downgrade();
        history.connect_load_finished(glib::clone!(
            #[strong]
            view,
            move |_| {
                if let Some(view) = view.upgrade() {
                    // No update here: a failed page would load again at once.
                    view.imp().reach_target();
                }
            }
        ));
        let selection = self.message_selection.downgrade();
        history.connect_message_deleted(move |id| {
            if let Some(selection) = selection.upgrade() {
                selection.remove(id);
            }
        });
        history.connect_has_newer_notify(glib::clone!(
            #[strong]
            view,
            move |_| {
                if let Some(view) = view.upgrade() {
                    view.imp().queue_update();
                }
            }
        ));
        history.connect_sponsored_loaded(glib::clone!(
            #[strong]
            view,
            move |_| {
                if let Some(view) = view.upgrade() {
                    // A view at the bottom shows the new part of the last row.
                    view.imp().follow();
                    view.imp().queue_update();
                }
            }
        ));
        let handler = session.connect_connection_state_notify(glib::clone!(
            #[strong]
            view,
            move |_| {
                if let Some(view) = view.upgrade() {
                    view.imp().retry_load();
                }
            }
        ));
        self.connection_handler.replace(Some(handler));
        let handler = chat.connect_notify_local(Some("unread-count"), move |_, _| {
            if let Some(view) = view.upgrade() {
                view.imp().show_unread_count();
            }
        });
        self.unread_handler.replace(Some(handler));
    }

    /// Loads again what failed without a connection. A failed page does not retry by
    /// itself, so that an offline view makes no request loop.
    fn retry_load(&self) {
        let Some(shown) = self.shown() else {
            return;
        };
        if shown.session.connection_state() != ConnectionState::Ready {
            return;
        }
        shown.history.retry_sponsored();
        // An empty view has no row to scroll to, so it opens the chat again.
        if self.selection.n_items() == 0 {
            self.open(Target::of_opened_chat(
                shown.chat.unread_count(),
                shown.chat.last_read_inbox_id(),
            ));
        } else {
            self.queue_update();
        }
    }

    /// Replaces the window of the history and goes to the target when it loads.
    fn open(&self, target: Target) {
        let Some(shown) = self.shown() else {
            return;
        };
        self.tracker.borrow_mut().load();
        self.target.set(Some(target));
        let client = shown.session.client();
        if target == Target::FirstUnread {
            shown
                .history
                .open_at(client, shown.chat.last_read_inbox_id());
        } else {
            shown.history.open_at_end(client);
        }
    }

    /// Only the new target keeps the mark while the keyboard moves through messages.
    pub(super) fn show_reply_target(&self, message_id: i64) {
        let previous = self.reply_mark.replace(message_id);
        let previous = self
            .shown()
            .and_then(|shown| shown.history.message(previous));
        if let Some(message) = previous {
            message.set_is_highlighted(false);
        }
        self.jump_to(message_id);
    }

    fn jump_to(&self, message_id: i64) {
        let Some(shown) = self.shown() else {
            return;
        };
        self.tracker.borrow_mut().load();
        self.target.set(Some(Target::Message(message_id)));
        let is_loaded = shown
            .history
            .jump_to(shown.session.client(), message_id)
            .is_some();
        if is_loaded {
            self.reach_target();
        }
    }

    /// Moves the view to the pending target, if there is one.
    fn reach_target(&self) {
        let (Some(target), Some(shown)) = (self.target.take(), self.shown()) else {
            return;
        };
        match target {
            Target::Bottom => self.settle_at_bottom(),
            Target::FirstUnread => match shown.history.first_unread_id() {
                Some(message_id) => self.show_message(message_id),
                None => self.settle_at_bottom(),
            },
            Target::Message(message_id) => {
                self.show_message(message_id);
                if let Some(message) = shown.history.message(message_id) {
                    message.highlight();
                }
            }
        }
    }

    fn settle_at_bottom(&self) {
        self.tracker.borrow_mut().settle(true);
        self.follow();
    }

    /// Scrolls the message to the top third of the view.
    fn show_message(&self, message_id: i64) {
        self.after_frame(move |view| {
            if let Some(position) = view.position_of(message_id) {
                view.scroll_to(position);
            }
            // `scroll_to` cannot set an offset: move the row after it is on screen.
            view.after_frame(move |view| {
                view.align(message_id);
                let is_at_bottom = view.is_at_newest();
                view.tracker.borrow_mut().settle(is_at_bottom);
                view.queue_update();
            });
        });
    }

    fn align(&self, message_id: i64) {
        let bounds = self
            .rows()
            .find(|(_, message)| message.id() == message_id)
            .and_then(|(row, _)| row.compute_bounds(&*self.list_view));
        if let Some(bounds) = bounds {
            let adjustment = self.scrolled_window.vadjustment();
            let offset = f64::from(bounds.y()) - adjustment.page_size() * TARGET_PLACE;
            adjustment.set_value(adjustment.value() + offset);
        }
    }

    /// Keeps the newest message in view, if the view is at the bottom.
    fn follow(&self) {
        if !self.tracker.borrow_mut().follow() {
            return;
        }
        // The list can reach a new row only after one painted frame (D-024).
        self.after_frame(Self::pin_to_bottom);
    }

    /// Ends a scroll that `follow` or `go_to_bottom` started.
    fn pin_to_bottom(&self) {
        if self.tracker.borrow().state() == ScrollState::Loading {
            return;
        }
        if let Some(last) = self.selection.n_items().checked_sub(1) {
            self.scroll_to(last);
        }
        self.after_frame(|view| {
            view.tracker.borrow_mut().end_scroll();
            view.queue_update();
        });
    }

    pub(super) fn jump_to_bottom(&self) {
        let Some(shown) = self.shown() else {
            return;
        };
        if shown.history.has_newer() {
            self.open(Target::Bottom);
            return;
        }
        self.target.set(None);
        self.tracker.borrow_mut().go_to_bottom();
        self.queue_update();
        let viewport = self.viewport();
        if viewport.is_near_bottom() {
            self.animate_to(viewport);
        } else {
            self.pin_to_bottom();
        }
    }

    /// libadwaita skips the animation when the user turns animations off.
    fn animate_to(&self, viewport: Viewport) {
        let adjustment = self.scrolled_window.vadjustment();
        let animation = adw::TimedAnimation::new(
            &*self.list_view,
            viewport.top,
            viewport.bottom_top(),
            JUMP_ANIMATION_MS,
            adw::CallbackAnimationTarget::new(move |value| adjustment.set_value(value)),
        );
        let view = self.obj().downgrade();
        animation.connect_done(move |_| {
            if let Some(view) = view.upgrade() {
                view.imp().pin_to_bottom();
            }
        });
        animation.play();
    }

    fn scroll_pages(&self, pages: f64) {
        let adjustment = self.scrolled_window.vadjustment();
        adjustment.set_value(adjustment.value() + pages * adjustment.page_size());
    }

    /// Reads the position after the next layout. Many calls make one update.
    fn queue_update(&self) {
        if self.is_update_queued.replace(true) {
            return;
        }
        let view = self.obj().downgrade();
        self.list_view.add_tick_callback(move |_, _| {
            if let Some(view) = view.upgrade() {
                view.imp().is_update_queued.set(false);
                view.imp().update();
            }
            glib::ControlFlow::Break
        });
    }

    fn update(&self) {
        let Some(shown) = self.shown() else {
            return;
        };
        let is_at_bottom = self.is_at_newest();
        self.tracker.borrow_mut().scrolled(is_at_bottom);
        let has_newer = shown.history.has_newer();
        let shows_button = self.tracker.borrow().shows_jump_button(has_newer);
        self.jump_overlay.set_visible(shows_button);
        if self.tracker.borrow().state() != ScrollState::Loading {
            self.load_edges(&shown);
        }
        // A view that still opens or jumps did not reach the end yet.
        if is_at_bottom && self.tracker.borrow().is_settled() {
            shown.history.load_sponsored(shown.session.client());
        }
        self.mark_viewed(&shown);
    }

    /// Reads the messages in view, if the user can see them: the window is active and
    /// the view does not move by itself. A hidden page has no mapped rows.
    fn mark_viewed(&self, shown: &Shown) {
        let is_active = self.window().is_some_and(|window| window.is_active());
        if !is_active || !self.tracker.borrow().is_settled() {
            return;
        }
        let mut read_ids = Vec::new();
        for (row, message) in self.rows() {
            if self.visible_part(&row.message_area()) >= VIEWED_FRACTION {
                read_ids.push(message.id());
            }
            // A sponsored message counts when its entire text is in view. Its button
            // does not count.
            if let Some((id, text_area)) = row.sponsored_text()
                && self.visible_part(&text_area) >= WHOLE_FRACTION
            {
                shown.history.view_sponsored(id);
            }
        }
        shown.history.view_messages(read_ids);
    }

    fn load_edges(&self, shown: &Shown) {
        let positions: Vec<u32> = self
            .rows()
            .filter(|(row, _)| self.visible_part(row) > 0.0)
            .filter_map(|(_, message)| shown.history.position_of(message.id()))
            .collect();
        let (Some(&first), Some(&last)) = (positions.iter().min(), positions.iter().max()) else {
            return;
        };
        if is_near_start(first) {
            shown.history.load_older(shown.session.client());
        }
        if is_near_end(last, self.selection.n_items()) {
            shown.history.load_newer(shown.session.client());
        }
    }

    /// Returns the row widgets of the list with their messages, in no order.
    fn rows(&self) -> impl Iterator<Item = (TelegraphMessageRow, Message)> {
        std::iter::successors(self.list_view.first_child(), gtk::Widget::next_sibling)
            .filter_map(|item| item.first_child().and_downcast::<TelegraphMessageRow>())
            .filter_map(|row| row.message().map(|message| (row, message)))
    }

    /// Returns the part of a row, or of a widget in it, that is in view. The list keeps rows outside the view
    /// too.
    fn visible_part(&self, part: &impl IsA<gtk::Widget>) -> f32 {
        if !part.is_mapped() {
            return 0.0;
        }
        let view = self.list_view.compute_bounds(&*self.list_view);
        part.compute_bounds(&*self.list_view)
            .zip(view)
            .map_or(0.0, |(row, view)| visible_fraction(&row, &view))
    }

    fn viewport(&self) -> Viewport {
        let adjustment = self.scrolled_window.vadjustment();
        Viewport {
            top: adjustment.value(),
            height: adjustment.page_size(),
            content_height: adjustment.upper(),
        }
    }

    /// Returns `true` if the view shows the newest message of the chat.
    fn is_at_newest(&self) -> bool {
        self.viewport().is_at_bottom()
            && self.shown().is_some_and(|shown| !shown.history.has_newer())
    }

    fn show_unread_count(&self) {
        let count = self.shown().map_or(0, |shown| shown.chat.unread_count());
        let badge = unread_badge(count, false);
        self.unread_label.set_visible(badge.is_some());
        self.unread_label
            .set_label(badge.as_deref().unwrap_or_default());
        let description = u32::try_from(count).map_or_else(
            |_| String::new(),
            |count| {
                ngettext("{count} unread message", "{count} unread messages", count)
                    .replace("{count}", &count.to_string())
            },
        );
        self.jump_button
            .update_property(&[gtk::accessible::Property::Description(&description)]);
    }

    /// Runs `action` after the list has a height and painted one more frame. It does not
    /// run if the view shows another history then.
    fn after_frame(&self, action: impl Fn(&Self) + 'static) {
        let Some(history) = self.shown().map(|shown| shown.history.downgrade()) else {
            return;
        };
        let view = self.obj().downgrade();
        let has_frame = Cell::new(false);
        self.list_view.add_tick_callback(move |list_view, _| {
            if list_view.height() == 0 || !has_frame.replace(true) {
                return glib::ControlFlow::Continue;
            }
            if let Some(view) = view.upgrade() {
                let imp = view.imp();
                if imp.shown().map(|shown| shown.history) == history.upgrade() {
                    action(imp);
                }
            }
            glib::ControlFlow::Break
        });
    }

    /// Returns a copy, so that no borrow stays while signals run.
    fn shown(&self) -> Option<Shown> {
        self.shown.borrow().clone()
    }

    fn position_of(&self, message_id: i64) -> Option<u32> {
        self.shown()?.history.position_of(message_id)
    }

    fn scroll_to(&self, position: u32) {
        self.list_view
            .scroll_to(position, gtk::ListScrollFlags::NONE, None);
    }
}
