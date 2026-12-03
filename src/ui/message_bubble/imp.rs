// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphMessageBubble`.

use adw::subclass::prelude::*;
use gettextrs::ngettext;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use super::BubbleContent;
use super::trailing_layout::TrailingLayout;
use crate::session::MessageGroupPosition;
use crate::ui::delivery::Delivery;
use crate::ui::formatted_text::TelegraphFormattedText;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/message_bubble.ui")]
pub struct TelegraphMessageBubble {
    #[template_child]
    sender_label: TemplateChild<gtk::Label>,
    #[template_child]
    text: TemplateChild<TelegraphFormattedText>,
    #[template_child]
    edited_label: TemplateChild<gtk::Label>,
    #[template_child]
    signature_label: TemplateChild<gtk::Label>,
    #[template_child]
    views_box: TemplateChild<gtk::Box>,
    #[template_child]
    views_label: TemplateChild<gtk::Label>,
    #[template_child]
    time_label: TemplateChild<gtk::Label>,
    #[template_child]
    delivery_icon: TemplateChild<gtk::Image>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphMessageBubble {
    const NAME: &'static str = "TelegraphMessageBubble";
    type Type = super::TelegraphMessageBubble;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        TelegraphFormattedText::ensure_type();
        TrailingLayout::ensure_type();
        klass.set_accessible_role(gtk::AccessibleRole::Group);
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphMessageBubble {}
impl WidgetImpl for TelegraphMessageBubble {}
impl BoxImpl for TelegraphMessageBubble {}

impl TelegraphMessageBubble {
    pub(super) fn show_content(&self, content: &BubbleContent) {
        self.show_sender(content.sender.as_ref());
        self.text.set_blocks(
            &content.blocks,
            content.spoilers_revealed,
            content.expanded_quotes,
        );
        self.show_metadata(content);
        self.show_style(content);
    }

    fn show_sender(&self, sender: Option<&(String, &'static str)>) {
        self.sender_label.set_visible(sender.is_some());
        let Some((name, color)) = sender else {
            return;
        };
        self.sender_label.set_label(name);
        self.sender_label
            .set_css_classes(&["message-sender", "caption-heading", color]);
    }

    fn show_metadata(&self, content: &BubbleContent) {
        self.edited_label.set_visible(content.edited);
        self.signature_label
            .set_visible(!content.signature.is_empty());
        self.signature_label.set_label(&content.signature);
        self.show_views(content.views);
        self.time_label.set_label(&content.time);
        Delivery::show_in(content.delivery, &self.delivery_icon);
    }

    fn show_views(&self, views: Option<i32>) {
        self.views_box.set_visible(views.is_some());
        let Some(views) = views else {
            return;
        };
        let count = u32::try_from(views).unwrap_or_default();
        let description =
            ngettext("{n} view", "{n} views", count).replace("{n}", &views.to_string());
        self.views_label.set_label(&views.to_string());
        self.views_box.set_tooltip_text(Some(&description));
    }

    fn show_style(&self, content: &BubbleContent) {
        let side = if content.is_outgoing {
            "outgoing"
        } else {
            "incoming"
        };
        let place = match content.group {
            MessageGroupPosition::First => "first",
            MessageGroupPosition::Middle => "middle",
            MessageGroupPosition::Last => "last",
            MessageGroupPosition::Single => "single",
        };
        self.obj().set_css_classes(&["message-bubble", side, place]);
    }
}
