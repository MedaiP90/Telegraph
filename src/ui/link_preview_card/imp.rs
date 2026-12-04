// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphLinkPreviewCard`.

use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, gdk, glib};

use super::PreviewContent;
use crate::session::Session;
use crate::ui::formatted_text::open_url;
use crate::ui::photo_loader::PhotoLoader;

/// The user looks at the message, so its photo goes before the avatars.
const DOWNLOAD_PRIORITY: i32 = 16;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/link_preview_card.ui")]
pub struct TelegraphLinkPreviewCard {
    #[template_child]
    site_name: TemplateChild<gtk::Label>,
    #[template_child]
    title: TemplateChild<gtk::Label>,
    #[template_child]
    description: TemplateChild<gtk::Label>,
    #[template_child]
    media: TemplateChild<gtk::Label>,
    #[template_child]
    small_photo: TemplateChild<gtk::Image>,
    #[template_child]
    large_frame: TemplateChild<adw::Clamp>,
    #[template_child]
    large_photo: TemplateChild<gtk::Picture>,
    content: RefCell<Option<PreviewContent>>,
    /// Loads the photo of the content.
    photo: PhotoLoader,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphLinkPreviewCard {
    const NAME: &'static str = "TelegraphLinkPreviewCard";
    type Type = super::TelegraphLinkPreviewCard;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphLinkPreviewCard {
    fn dispose(&self) {
        // The file lives longer than the widget.
        self.photo.cancel();
    }
}

impl WidgetImpl for TelegraphLinkPreviewCard {}
impl BinImpl for TelegraphLinkPreviewCard {}

#[gtk::template_callbacks]
impl TelegraphLinkPreviewCard {
    #[template_callback]
    fn on_clicked(&self) {
        // The dialog can change the card, so the borrow must end first.
        let content = self.content.borrow().clone();
        if let Some(content) = content {
            open_url(
                self.obj().upcast_ref(),
                &content.data.url,
                content.needs_confirmation,
            );
        }
    }

    pub(super) fn set_content(&self, content: Option<&PreviewContent>) {
        // A photo of the same content stays: a new status of the message must not blink.
        if self.content.borrow().as_ref() == content {
            return;
        }
        self.content.replace(content.cloned());
        self.photo.cancel();
        self.show_texture(None);
        let Some(content) = content else {
            return;
        };
        let data = &content.data;
        show_text(&self.site_name, &data.site_name);
        show_text(&self.title, &data.title);
        show_text(&self.description, &data.description);
        show_text(&self.media, &content.media_label());
    }

    pub(super) fn show_photo(&self, session: &Session) {
        let file_id = self
            .content
            .borrow()
            .as_ref()
            .map_or(0, |content| content.data.photo);
        if file_id == 0 {
            return;
        }
        let card = self.obj().downgrade();
        self.photo
            .load(session, file_id, DOWNLOAD_PRIORITY, move |texture| {
                if let Some(card) = card.upgrade() {
                    card.imp().show_texture(Some(texture));
                }
            });
    }

    /// Shows the photo at the place that the content asks for. `None` hides it.
    fn show_texture(&self, texture: Option<&gdk::Texture>) {
        let is_large = self
            .content
            .borrow()
            .as_ref()
            .is_some_and(|content| content.data.is_large);
        let small = texture.filter(|_| !is_large);
        let large = texture.filter(|_| is_large);
        self.small_photo.set_paintable(small);
        self.small_photo.set_visible(small.is_some());
        self.large_photo.set_paintable(large);
        self.large_frame.set_visible(large.is_some());
    }
}

fn show_text(label: &gtk::Label, text: &str) {
    label.set_label(text);
    label.set_visible(!text.is_empty());
}
