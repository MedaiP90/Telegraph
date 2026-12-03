// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphSidebar`.

use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use gettextrs::ngettext;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gio, glib};
use telegraph_core::ChatListId;

use super::{ARCHIVE_TAG, chat_actions};
use crate::session::{Chat, ChatListModel, Session};
use crate::ui::chat_list_page::TelegraphChatListPage;
use crate::ui::chat_row::{day_number, unread_badge};
use crate::ui::folder_switcher::TelegraphFolderSwitcher;
use crate::ui::primary_menu_button::TelegraphPrimaryMenuButton;

/// Avatar size of a row on a wide view, in pixels.
const AVATAR_SIZE: i32 = 48;
/// A timer does not count the suspend time, so look at the date often.
const DATE_CHECK_SECONDS: u32 = 60;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphSidebar)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/sidebar.ui")]
pub struct TelegraphSidebar {
    #[template_child]
    toast_overlay: TemplateChild<adw::ToastOverlay>,
    #[template_child]
    pub(super) navigation: TemplateChild<adw::NavigationView>,
    #[template_child]
    archive_box: TemplateChild<gtk::ListBox>,
    #[template_child]
    archive_row: TemplateChild<adw::ActionRow>,
    #[template_child]
    archive_badge: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) main_page: TemplateChild<TelegraphChatListPage>,
    /// The Main page and the page of each folder that the user opened.
    #[template_child]
    pub(super) folder_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    pub(super) folder_tabs: TemplateChild<TelegraphFolderSwitcher>,
    #[template_child]
    pub(super) archive_page: TemplateChild<TelegraphChatListPage>,
    /// The chat that the user selected. Both list pages highlight it.
    #[property(get, set = Self::set_active_chat, nullable, explicit_notify)]
    active_chat: RefCell<Option<Chat>>,
    /// Avatar size of the rows. A narrow view makes it smaller.
    #[property(get, set)]
    avatar_size: Cell<i32>,
    /// Number of the current day, for the times of the rows.
    #[property(get, set = Self::set_today, explicit_notify)]
    today: Cell<i32>,
    /// A narrow view shows the folders as tabs above the list.
    #[property(get, set)]
    show_folder_tabs: Cell<bool>,
    /// The `folder` actions. The tabs and the rail of the main view use them.
    pub(super) folder_actions: gio::SimpleActionGroup,
    pub(super) session: RefCell<Option<Session>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphSidebar {
    const NAME: &'static str = "TelegraphSidebar";
    type Type = super::TelegraphSidebar;
    type ParentType = adw::NavigationPage;

    fn class_init(klass: &mut Self::Class) {
        TelegraphPrimaryMenuButton::ensure_type();
        TelegraphChatListPage::ensure_type();
        TelegraphFolderSwitcher::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphSidebar {
    fn constructed(&self) {
        self.parent_constructed();
        self.bind_pages();
        self.obj().set_avatar_size(AVATAR_SIZE);
        self.watch_date();
    }
}
impl WidgetImpl for TelegraphSidebar {}
impl NavigationPageImpl for TelegraphSidebar {}

impl TelegraphSidebar {
    /// Shows the chats of the session. Call it one time.
    pub(super) fn set_session(&self, session: &Session) {
        chat_actions::install(&self.obj(), session);
        self.session.replace(Some(session.clone()));
        self.main_page.set_session(session, ChatListId::Main);
        self.archive_page.set_session(session, ChatListId::Archive);
        self.watch_archive(&session.chat_list(ChatListId::Archive));
        self.watch_folders(session);
    }

    pub(super) fn show_toast(&self, message: &str) {
        self.toast_overlay.add_toast(adw::Toast::new(message));
    }

    /// Returns the list that the sidebar shows now.
    pub(super) fn visible_list(&self) -> ChatListId {
        if self.navigation.visible_page_tag().as_deref() == Some(ARCHIVE_TAG) {
            ChatListId::Archive
        } else {
            self.visible_folder_page()
                .list()
                .unwrap_or(ChatListId::Main)
        }
    }

    /// Keeps the pages equal to the sidebar.
    fn bind_pages(&self) {
        self.bind_page(&self.main_page);
        self.bind_page(&self.archive_page);
    }

    pub(super) fn bind_page(&self, page: &TelegraphChatListPage) {
        let sidebar = self.obj();
        sidebar
            .bind_property("active-chat", page, "active-chat")
            .bidirectional()
            .sync_create()
            .build();
        sidebar
            .bind_property("avatar-size", page, "avatar-size")
            .sync_create()
            .build();
        sidebar
            .bind_property("today", page, "today")
            .sync_create()
            .build();
    }

    /// The row of the archive follows the Archive list.
    fn watch_archive(&self, archive: &ChatListModel) {
        // The model lives longer than the widget, so the handlers hold weak references.
        archive.connect_items_changed(glib::clone!(
            #[weak(rename_to = sidebar)]
            self.obj(),
            move |archive, _, _, _| sidebar.imp().update_archive_row(archive)
        ));
        archive.connect_unread_count_notify(glib::clone!(
            #[weak(rename_to = sidebar)]
            self.obj(),
            move |archive| sidebar.imp().update_archive_row(archive)
        ));
        self.update_archive_row(archive);
    }

    /// Only the Main list shows the row of the archive.
    pub(super) fn update_archive_row(&self, archive: &ChatListModel) {
        self.archive_box
            .set_visible(archive.n_items() > 0 && self.shows_main_folder());
        let count = archive.unread_count();
        let badge = unread_badge(count, false);
        self.archive_badge.set_visible(badge.is_some());
        self.archive_badge.set_label(&badge.unwrap_or_default());
        let description = u32::try_from(count)
            .ok()
            .filter(|&count| count > 0)
            .map_or_else(String::new, |count| {
                ngettext("{count} unread message", "{count} unread messages", count)
                    .replace("{count}", &count.to_string())
            });
        self.archive_row
            .upcast_ref::<gtk::Widget>()
            .update_property(&[gtk::accessible::Property::Description(&description)]);
    }

    fn watch_date(&self) {
        glib::timeout_add_seconds_local(
            DATE_CHECK_SECONDS,
            glib::clone!(
                #[weak(rename_to = sidebar)]
                self.obj(),
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || {
                    if let Ok(now) = glib::DateTime::now_local() {
                        sidebar.set_today(day_number(&now));
                    }
                    glib::ControlFlow::Continue
                }
            ),
        );
    }

    fn set_today(&self, day: i32) {
        if self.today.replace(day) != day {
            self.obj().notify_today();
        }
    }

    fn set_active_chat(&self, chat: Option<Chat>) {
        if *self.active_chat.borrow() == chat {
            return;
        }
        self.active_chat.replace(chat);
        self.obj().notify_active_chat();
    }
}
