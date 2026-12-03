// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphAvatar`.

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, accessible, glib};

use super::content::{AvatarContent, SpecialChats, sources};
use crate::session::{Session, TelegraphFile};

/// Avatars are not urgent: `TDLib` gives other downloads priority over them.
const DOWNLOAD_PRIORITY: i32 = 1;

#[derive(CompositeTemplate, Debug, Default, glib::Properties)]
#[properties(wrapper_type = super::TelegraphAvatar)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/avatar.ui")]
pub struct TelegraphAvatar {
    #[template_child]
    pub avatar: TemplateChild<adw::Avatar>,
    #[template_child]
    online_dot: TemplateChild<gtk::Box>,
    /// The account of the item. It downloads the photo.
    #[property(get, set = Self::set_session, nullable)]
    session: RefCell<Option<Session>>,
    /// The `User` or `Chat` that the avatar shows.
    #[property(get, set = Self::set_item, nullable)]
    item: RefCell<Option<glib::Object>>,
    /// Width and height in pixels. -1 for the natural size.
    #[property(get = Self::size, set = Self::set_size, minimum = -1, default = -1)]
    size: PhantomData<i32>,
    /// File ID of the photo to show. A photo that loads late must match it.
    photo: Cell<i32>,
    /// Handlers on the item and on the user of a chat.
    item_handlers: RefCell<Vec<(glib::Object, glib::SignalHandlerId)>>,
    /// The file whose download the avatar waits for.
    file_handler: RefCell<Option<(TelegraphFile, glib::SignalHandlerId)>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphAvatar {
    const NAME: &'static str = "TelegraphAvatar";
    type Type = super::TelegraphAvatar;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TelegraphAvatar {
    fn dispose(&self) {
        // The item and the file live longer than the widget.
        self.unwatch_item();
        self.unwatch_file();
    }
}

impl WidgetImpl for TelegraphAvatar {}
impl BinImpl for TelegraphAvatar {}

impl TelegraphAvatar {
    fn set_session(&self, session: Option<Session>) {
        self.session.replace(session);
        self.refresh();
    }

    fn set_item(&self, item: Option<glib::Object>) {
        self.unwatch_item();
        self.item.replace(item);
        self.watch_item();
        self.refresh();
    }

    fn size(&self) -> i32 {
        self.avatar.size()
    }

    fn set_size(&self, size: i32) {
        self.avatar.set_size(size);
    }

    fn watch_item(&self) {
        let Some(item) = self.item.borrow().clone() else {
            return;
        };
        let mut handlers = Vec::new();
        for (object, names) in sources(&item) {
            for name in names {
                let avatar = self.obj().downgrade();
                let handler = object.connect_notify_local(Some(name), move |_, _| {
                    if let Some(avatar) = avatar.upgrade() {
                        avatar.imp().refresh();
                    }
                });
                handlers.push((object.clone(), handler));
            }
        }
        self.item_handlers.replace(handlers);
    }

    fn unwatch_item(&self) {
        for (object, handler) in self.item_handlers.take() {
            object.disconnect(handler);
        }
    }

    fn unwatch_file(&self) {
        if let Some((file, handler)) = self.file_handler.take() {
            file.disconnect(handler);
        }
    }

    /// Shows the name or symbol of the item at once, and then its photo.
    fn refresh(&self) {
        self.unwatch_file();
        let session = self.session.borrow().clone();
        let content = match (&session, self.item.borrow().as_ref()) {
            (Some(session), Some(item)) => AvatarContent::of(item, special_chats(session)),
            _ => AvatarContent::default(),
        };
        self.show_loaded_content(session.as_ref(), &content);
    }

    pub(super) fn show_named_photo(&self, session: &Session, name: &str, photo: i32) {
        self.unwatch_item();
        self.unwatch_file();
        self.item.replace(None);
        self.session.replace(Some(session.clone()));
        let content = AvatarContent {
            name: name.to_owned(),
            photo,
            ..AvatarContent::default()
        };
        self.show_loaded_content(Some(session), &content);
    }

    fn show_loaded_content(&self, session: Option<&Session>, content: &AvatarContent) {
        self.show_content(content);
        self.photo.set(content.photo);
        if let Some(session) = session
            && content.photo != 0
        {
            self.show_photo(session, content.photo);
        }
    }

    fn show_content(&self, content: &AvatarContent) {
        let avatar = self.avatar.get();
        avatar.set_text(Some(&content.name));
        avatar.set_icon_name(content.icon);
        avatar.set_show_initials(content.icon.is_none());
        avatar.set_custom_image(gtk::gdk::Paintable::NONE);
        self.online_dot.set_visible(content.online);
        // The Rust binding of `AdwAvatar` does not declare `Accessible`: use the widget type.
        avatar
            .upcast_ref::<gtk::Widget>()
            .update_property(&[accessible::Property::Label(&content.name)]);
    }

    /// Shows the photo from the cache, from the disk, or after its download.
    fn show_photo(&self, session: &Session, file_id: i32) {
        if let Some(texture) = session.cached_texture(file_id) {
            self.avatar.set_custom_image(Some(&texture));
            return;
        }
        let file = session.file(file_id);
        if file.is_completed() {
            self.load_photo(session, &file);
            return;
        }
        let handler = file.connect_is_completed_notify(glib::clone!(
            #[weak(rename_to = avatar)]
            self.obj(),
            #[weak]
            session,
            move |file| {
                if file.is_completed() {
                    avatar.imp().load_photo(&session, file);
                }
            }
        ));
        self.file_handler.replace(Some((file.clone(), handler)));
        file.download(session.client(), DOWNLOAD_PRIORITY);
    }

    fn load_photo(&self, session: &Session, file: &TelegraphFile) {
        let avatar = self.obj().downgrade();
        let session = session.clone();
        let file = file.clone();
        glib::spawn_future_local(async move {
            let Some(texture) = session.load_texture(&file).await else {
                return;
            };
            let Some(avatar) = avatar.upgrade() else {
                return;
            };
            let imp = avatar.imp();
            // A recycled row can show another item or account by now.
            let is_current =
                imp.photo.get() == file.id() && imp.session.borrow().as_ref() == Some(&session);
            if is_current {
                imp.avatar.set_custom_image(Some(&texture));
            }
        });
    }
}

fn special_chats(session: &Session) -> SpecialChats {
    SpecialChats {
        saved_messages: session.my_id(),
        replies: session.replies_chat_id(),
    }
}
