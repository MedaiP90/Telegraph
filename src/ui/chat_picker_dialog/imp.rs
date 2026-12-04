// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphChatPickerDialog`.

use std::cell::{OnceCell, RefCell};
use std::fmt;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{CompositeTemplate, glib, pango};
use telegraph_core::{CanSend, ChatListId};

use super::{PickedChats, matches_search};
use crate::session::{Chat, ChatListModel, Session};
use crate::ui::avatar::TelegraphAvatar;
use crate::ui::chat_row::{chat_title, is_saved_messages};

const SEND_ACTION: &str = "picker.send";
/// Avatar size of a row, in pixels. With the margins, the row is a touch target.
const AVATAR_SIZE: i32 = 36;

type SendCallback = Box<dyn Fn(PickedChats)>;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/chat_picker_dialog.ui")]
pub struct TelegraphChatPickerDialog {
    #[template_child]
    pub(super) options_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    chips_scroller: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    chips: TemplateChild<adw::WrapBox>,
    #[template_child]
    search_entry: TemplateChild<gtk::SearchEntry>,
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    list_view: TemplateChild<gtk::ListView>,
    #[template_child]
    comment_entry: TemplateChild<gtk::Entry>,
    pub(super) on_send: RefCell<Option<SendCallback>>,
    session: OnceCell<Session>,
    filter: gtk::CustomFilter,
    filtered: gtk::FilterListModel,
    /// The selected chats. They stay selected while the search hides them.
    chosen: RefCell<Vec<Chat>>,
    /// The check button of each row that shows a chat now.
    checks: RefCell<Vec<(Chat, gtk::CheckButton)>>,
    /// The handler that loads the whole list while the dialog is open.
    loading: RefCell<Option<(ChatListModel, glib::SignalHandlerId)>>,
}

impl fmt::Debug for TelegraphChatPickerDialog {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TelegraphChatPickerDialog")
            .finish_non_exhaustive()
    }
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphChatPickerDialog {
    const NAME: &'static str = "TelegraphChatPickerDialog";
    type Type = super::TelegraphChatPickerDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
        klass.install_action(SEND_ACTION, None, |dialog, _, _| dialog.imp().send());
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphChatPickerDialog {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().action_set_enabled(SEND_ACTION, false);
        self.filtered.set_filter(Some(&self.filter));
        self.filtered.connect_items_changed(glib::clone!(
            #[weak(rename_to = dialog)]
            self.obj(),
            move |_, _, _, _| dialog.imp().show_results()
        ));
        self.list_view.set_factory(Some(&self.row_factory()));
        self.list_view
            .set_model(Some(&gtk::NoSelection::new(Some(self.filtered.clone()))));
    }
}

impl WidgetImpl for TelegraphChatPickerDialog {}

impl AdwDialogImpl for TelegraphChatPickerDialog {
    fn closed(&self) {
        // The model lives longer than the dialog.
        if let Some((model, handler)) = self.loading.take() {
            model.disconnect(handler);
        }
    }
}

#[gtk::template_callbacks]
impl TelegraphChatPickerDialog {
    #[template_callback]
    fn on_search_changed(&self) {
        self.filter.changed(gtk::FilterChange::Different);
    }

    /// Enter in the search field toggles the first result.
    #[template_callback]
    fn on_search_activated(&self) {
        self.on_row_activated(0);
    }

    /// The search field takes Escape, so close the dialog here.
    #[template_callback]
    fn on_search_stopped(&self) {
        self.obj().close();
    }

    #[template_callback]
    fn on_row_activated(&self, position: u32) {
        if let Some(chat) = self.filtered.item(position).and_downcast::<Chat>() {
            let is_chosen = self.is_chosen(&chat);
            self.choose(&chat, !is_chosen);
        }
    }

    #[template_callback]
    fn on_comment_activated(&self) {
        self.send();
    }

    pub(super) fn set_session(&self, session: &Session) {
        self.session
            .set(session.clone())
            .expect("internal error: a new dialog has no session");
        self.filter.set_filter_func(glib::clone!(
            #[weak(rename_to = dialog)]
            self.obj(),
            #[upgrade_or]
            false,
            move |item| item
                .downcast_ref::<Chat>()
                .is_some_and(|chat| dialog.imp().shows(chat))
        ));
        let model = session.chat_list(ChatListId::Main);
        self.filtered.set_model(Some(&model));
        self.load_all(&model, session);
        self.show_results();
    }

    /// The search is local, so it needs all the chats of the list.
    fn load_all(&self, model: &ChatListModel, session: &Session) {
        let client = session.client();
        let handler =
            model.connect_loaded_pages_notify(move |model| model.load_more(client.clone()));
        model.load_more(session.client());
        self.loading.replace(Some((model.clone(), handler)));
    }

    fn shows(&self, chat: &Chat) -> bool {
        chat.can_send() == CanSend::Yes
            && matches_search(&self.title_of(chat), &self.search_entry.text())
    }

    fn title_of(&self, chat: &Chat) -> String {
        let is_own = self
            .session
            .get()
            .is_some_and(|session| is_saved_messages(chat, session));
        chat_title(chat, is_own)
    }

    fn show_results(&self) {
        let name = if self.filtered.n_items() == 0 {
            "empty"
        } else {
            "list"
        };
        self.stack.set_visible_child_name(name);
    }

    fn is_chosen(&self, chat: &Chat) -> bool {
        self.chosen.borrow().contains(chat)
    }

    /// Selects or removes the chat, also in its row if one shows it.
    fn choose(&self, chat: &Chat, is_chosen: bool) {
        let check = self
            .checks
            .borrow()
            .iter()
            .find(|(shown, _)| shown == chat)
            .map(|(_, check)| check.clone());
        match check {
            // The handler of the check button stores the choice.
            Some(check) if check.is_active() != is_chosen => check.set_active(is_chosen),
            _ => self.store_choice(chat, is_chosen),
        }
    }

    fn store_choice(&self, chat: &Chat, is_chosen: bool) {
        if self.is_chosen(chat) == is_chosen {
            return;
        }
        if is_chosen {
            self.chosen.borrow_mut().push(chat.clone());
        } else {
            self.chosen.borrow_mut().retain(|other| other != chat);
        }
        self.show_choice();
    }

    /// Shows a chip for each selected chat.
    fn show_choice(&self) {
        let chosen = self.chosen.borrow().clone();
        self.chips.remove_all();
        for chat in &chosen {
            self.chips.append(&self.chip(chat));
        }
        self.chips_scroller.set_visible(!chosen.is_empty());
        self.obj()
            .action_set_enabled(SEND_ACTION, !chosen.is_empty());
    }

    /// Creates a button that removes the chat from the selection.
    fn chip(&self, chat: &Chat) -> gtk::Button {
        let title = self.title_of(chat);
        let content = gtk::Box::builder().spacing(6).build();
        content.append(
            &gtk::Label::builder()
                .label(&title)
                .ellipsize(pango::EllipsizeMode::End)
                .max_width_chars(20)
                .build(),
        );
        content.append(&gtk::Image::from_icon_name("window-close-symbolic"));
        let chip = gtk::Button::builder()
            .child(&content)
            .tooltip_text(gettext("Remove {name}").replace("{name}", &title))
            .build();
        chip.connect_clicked(glib::clone!(
            #[weak(rename_to = dialog)]
            self.obj(),
            #[weak]
            chat,
            move |_| dialog.imp().choose(&chat, false)
        ));
        chip
    }

    /// Creates the rows: avatar, title, and check button.
    fn row_factory(&self) -> gtk::SignalListItemFactory {
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(glib::clone!(
            #[weak(rename_to = dialog)]
            self.obj(),
            move |_, item| dialog.imp().set_up_row(list_item(item))
        ));
        factory.connect_bind(glib::clone!(
            #[weak(rename_to = dialog)]
            self.obj(),
            move |_, item| dialog.imp().bind_row(list_item(item))
        ));
        factory.connect_unbind(glib::clone!(
            #[weak(rename_to = dialog)]
            self.obj(),
            move |_, item| dialog.imp().unbind_row(list_item(item))
        ));
        factory
    }

    fn set_up_row(&self, item: &gtk::ListItem) {
        let row = gtk::Box::builder()
            .spacing(12)
            .margin_top(6)
            .margin_bottom(6)
            .margin_start(6)
            .margin_end(6)
            .build();
        let avatar: TelegraphAvatar = glib::Object::new();
        avatar.set_size(AVATAR_SIZE);
        row.append(&avatar);
        let title = gtk::Label::builder()
            .hexpand(true)
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        row.append(&title);
        // The row takes the keyboard focus and toggles the button.
        let check = gtk::CheckButton::builder()
            .valign(gtk::Align::Center)
            .focusable(false)
            .build();
        check.connect_toggled(glib::clone!(
            #[weak(rename_to = dialog)]
            self.obj(),
            #[weak]
            item,
            move |check| {
                if let Some(chat) = item.item().and_downcast::<Chat>() {
                    dialog.imp().store_choice(&chat, check.is_active());
                }
            }
        ));
        row.append(&check);
        item.set_child(Some(&row));
    }

    fn bind_row(&self, item: &gtk::ListItem) {
        let (Some(chat), Some((avatar, title, check))) =
            (item.item().and_downcast::<Chat>(), row_parts(item))
        else {
            return;
        };
        let name = self.title_of(&chat);
        title.set_label(&name);
        avatar.set_session(self.session.get());
        avatar.set_item(Some(chat.upcast_ref::<glib::Object>()));
        item.set_accessible_label(&name);
        check.update_property(&[gtk::accessible::Property::Label(&name)]);
        check.set_active(self.is_chosen(&chat));
        self.checks.borrow_mut().push((chat, check));
    }

    fn unbind_row(&self, item: &gtk::ListItem) {
        let Some((avatar, _, check)) = row_parts(item) else {
            return;
        };
        // The avatar stops its watches.
        avatar.set_item(None::<glib::Object>);
        self.checks
            .borrow_mut()
            .retain(|(_, other)| *other != check);
    }

    fn send(&self) {
        let chats = self.chosen.borrow().clone();
        if chats.is_empty() {
            return;
        }
        let picked = PickedChats {
            chats,
            comment: self.comment_entry.text().into(),
        };
        // Taken out, so a second Enter cannot send again.
        let callback = self.on_send.take();
        self.obj().close();
        if let Some(callback) = callback {
            callback(picked);
        }
    }
}

fn list_item(item: &glib::Object) -> &gtk::ListItem {
    item.downcast_ref()
        .expect("internal error: a list view factory gives list items")
}

/// Returns the widgets of a row that `set_up_row` made.
fn row_parts(item: &gtk::ListItem) -> Option<(TelegraphAvatar, gtk::Label, gtk::CheckButton)> {
    let avatar = item
        .child()?
        .first_child()
        .and_downcast::<TelegraphAvatar>()?;
    let title = avatar.next_sibling().and_downcast::<gtk::Label>()?;
    let check = title.next_sibling().and_downcast::<gtk::CheckButton>()?;
    Some((avatar, title, check))
}
