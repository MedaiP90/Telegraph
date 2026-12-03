// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphReplyPreview`.

use std::cell::Cell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use super::ReplyContent;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/reply_preview.ui")]
pub struct TelegraphReplyPreview {
    #[template_child]
    bar: TemplateChild<gtk::Box>,
    #[template_child]
    title_label: TemplateChild<gtk::Label>,
    #[template_child]
    quote_label: TemplateChild<gtk::Label>,
    #[template_child]
    text_label: TemplateChild<gtk::Label>,
    target: Cell<Option<i64>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphReplyPreview {
    const NAME: &'static str = "TelegraphReplyPreview";
    type Type = super::TelegraphReplyPreview;
    type ParentType = gtk::Button;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphReplyPreview {}
impl WidgetImpl for TelegraphReplyPreview {}

impl ButtonImpl for TelegraphReplyPreview {
    fn clicked(&self) {
        let Some(target) = self.target.get() else {
            return;
        };
        let action = "chat.jump-to-message";
        if let Err(error) = self
            .obj()
            .activate_action(action, Some(&target.to_variant()))
        {
            tracing::debug!("cannot activate {action}: {error}");
        }
    }
}

impl TelegraphReplyPreview {
    pub(super) fn set_content(&self, content: Option<&ReplyContent>) {
        let preview = self.obj();
        preview.set_visible(content.is_some());
        self.target.set(content.and_then(|content| content.target));
        let Some(content) = content else {
            return;
        };
        // Not `sensitive`: that dims a preview that only cannot jump.
        let can_jump = content.target.is_some();
        preview.set_can_target(can_jump);
        preview.set_focusable(can_jump);
        self.show_color(content.color);
        self.title_label.set_label(&content.title);
        self.quote_label.set_visible(content.is_quote);
        self.text_label.set_label(&content.text);
        self.text_label.set_visible(!content.text.is_empty());
        preview.update_property(&[gtk::accessible::Property::Label(&content.description())]);
    }

    /// The bar and the title use the color classes of the sender names.
    fn show_color(&self, color: Option<&str>) {
        let classes = |own: &'static str| {
            let mut classes = vec![own];
            if let Some(color) = color {
                classes.extend(["message-sender", color]);
            }
            classes
        };
        self.bar.set_css_classes(&classes("reply-bar"));
        self.title_label
            .set_css_classes(&classes("caption-heading"));
    }
}
