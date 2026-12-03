// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphChatHeader`.

use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use super::text::subtitle;
use crate::session::{Chat, ChatType, Session};
use crate::ui::avatar::TelegraphAvatar;
use crate::ui::chat_row::{Marks, chat_marks, chat_title, peer_user};

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/chat_header.ui")]
pub struct TelegraphChatHeader {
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
    subtitle_label: TemplateChild<gtk::Label>,
    bound: RefCell<Option<(Session, Chat)>>,
    /// Handlers on the chat and on the user or group behind it.
    handlers: RefCell<Vec<(glib::Object, glib::SignalHandlerId)>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphChatHeader {
    const NAME: &'static str = "TelegraphChatHeader";
    type Type = super::TelegraphChatHeader;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphAvatar::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphChatHeader {
    fn dispose(&self) {
        // The chat lives longer than the widget.
        self.unwatch();
    }
}

impl WidgetImpl for TelegraphChatHeader {}
impl BinImpl for TelegraphChatHeader {}

impl TelegraphChatHeader {
    pub(super) fn set_chat(&self, chat: Option<(&Session, &Chat)>) {
        self.unwatch();
        self.bound
            .replace(chat.map(|(session, chat)| (session.clone(), chat.clone())));
        self.avatar.set_session(chat.map(|(session, _)| session));
        self.avatar
            .set_item(chat.map(|(_, chat)| chat.clone().upcast::<glib::Object>()));
        if let Some((session, chat)) = chat {
            self.watch(session, chat);
            self.refresh();
        }
    }

    /// Any property of these objects can change the header.
    fn watch(&self, session: &Session, chat: &Chat) {
        let mut objects = vec![chat.clone().upcast::<glib::Object>(), chat.related_object()];
        // A secret chat has its user outside the related object.
        if let Some(user) = peer_user(chat, session) {
            let user = user.upcast::<glib::Object>();
            if !objects.contains(&user) {
                objects.push(user);
            }
        }
        // ponytail: "last seen" is not computed again at midnight. Add a day timer if needed.
        let handlers = objects
            .into_iter()
            .map(|object| {
                let header = self.obj().downgrade();
                let handler = object.connect_notify_local(None, move |_, _| {
                    if let Some(header) = header.upgrade() {
                        header.imp().refresh();
                    }
                });
                (object, handler)
            })
            .collect();
        self.handlers.replace(handlers);
    }

    fn unwatch(&self) {
        for (object, handler) in self.handlers.take() {
            object.disconnect(handler);
        }
    }

    fn refresh(&self) {
        let Some((session, chat)) = self.bound.borrow().clone() else {
            return;
        };
        let is_saved_messages =
            chat.chat_type() == ChatType::Private && chat.id() == session.my_id();
        self.title_label
            .set_label(&chat_title(&chat, is_saved_messages));
        let (marks, status) = if is_saved_messages {
            (Marks::default(), String::new())
        } else {
            (chat_marks(&chat, &session), subtitle(&chat, &session))
        };
        self.verified_icon.set_visible(marks.verified);
        self.premium_icon.set_visible(marks.premium);
        self.scam_label.set_visible(marks.scam);
        self.fake_label.set_visible(marks.fake);
        self.subtitle_label.set_visible(!status.is_empty());
        self.subtitle_label.set_label(&status);
    }
}
