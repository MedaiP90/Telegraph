// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphMessageBubble`.

use adw::subclass::prelude::*;
use gettextrs::ngettext;
use gtk::prelude::*;
use gtk::{CompositeTemplate, glib};

use super::trailing_layout::TrailingLayout;
use super::{BubbleContent, ForwardHeader, ForwardLink};
use crate::session::{MessageGroupPosition, Session};
use crate::ui::composer::Selection;
use crate::ui::delivery::Delivery;
use crate::ui::formatted_text::TelegraphFormattedText;
use crate::ui::link_preview_card::{PreviewContent, TelegraphLinkPreviewCard};
use crate::ui::reply_preview::TelegraphReplyPreview;

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/message_bubble.ui")]
pub struct TelegraphMessageBubble {
    #[template_child]
    sender_label: TemplateChild<gtk::Label>,
    #[template_child]
    forward_label: TemplateChild<gtk::Label>,
    #[template_child]
    reply_preview: TemplateChild<TelegraphReplyPreview>,
    #[template_child]
    text: TemplateChild<TelegraphFormattedText>,
    #[template_child]
    body: TemplateChild<gtk::Box>,
    #[template_child]
    preview_card: TemplateChild<TelegraphLinkPreviewCard>,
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
        TelegraphLinkPreviewCard::ensure_type();
        TrailingLayout::ensure_type();
        TelegraphReplyPreview::ensure_type();
        klass.set_accessible_role(gtk::AccessibleRole::Group);
        klass.bind_template();
        klass.bind_template_callbacks();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphMessageBubble {}
impl WidgetImpl for TelegraphMessageBubble {}
impl BoxImpl for TelegraphMessageBubble {}

#[gtk::template_callbacks]
impl TelegraphMessageBubble {
    /// Opens the first author of a forwarded message.
    #[template_callback]
    fn on_forward_link(&self, href: &str) -> glib::Propagation {
        if let Some(link) = ForwardLink::from_href(href) {
            let (action, id) = link.action();
            if let Err(error) = self.obj().activate_action(action, Some(&id.to_variant())) {
                tracing::debug!("cannot activate {action}: {error}");
            }
        }
        glib::Propagation::Stop
    }

    pub(super) fn show_content(&self, content: &BubbleContent) {
        self.show_sender(content.sender.as_ref());
        self.show_forward(content.forward.as_ref());
        self.reply_preview.set_content(content.reply.as_ref());
        self.text.set_protected(content.is_protected);
        self.text.set_blocks(
            &content.blocks,
            content.spoilers_revealed,
            content.expanded_quotes,
        );
        self.show_preview(content.preview.as_ref());
        self.show_metadata(content);
        self.show_style(content);
    }

    pub(super) fn selected_text(&self) -> Option<Selection> {
        self.text.selection()
    }

    pub(super) fn show_preview_photo(&self, session: &Session) {
        self.preview_card.show_photo(session);
    }

    fn show_preview(&self, preview: Option<&PreviewContent>) {
        self.preview_card.set_visible(preview.is_some());
        self.preview_card.set_content(preview);
        let is_above = preview.is_some_and(|preview| preview.data.is_above_text);
        let previous = if is_above {
            self.reply_preview.upcast_ref::<gtk::Widget>()
        } else {
            self.body.upcast_ref()
        };
        self.obj()
            .reorder_child_after(&*self.preview_card, Some(previous));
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

    fn show_forward(&self, forward: Option<&ForwardHeader>) {
        self.forward_label.set_visible(forward.is_some());
        if let Some(forward) = forward {
            self.forward_label.set_markup(&forward.markup());
        }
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
