// SPDX-License-Identifier: GPL-3.0-or-later

//! Private implementation of `TelegraphSponsoredMessageRow`.

use std::cell::{Cell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{CompositeTemplate, glib};
use telegraph_core::{
    SponsoredData, opens_without_confirmation, plain_text, public_username, to_blocks,
};

use super::report;
use crate::session::{Session, summary_text};
use crate::ui::avatar::TelegraphAvatar;
use crate::ui::formatted_text::TelegraphFormattedText;
use crate::ui::message_row::accent_class;
use crate::ui::request::run_on_runtime;

#[derive(Clone, Debug)]
struct Shown {
    session: Session,
    chat_id: i64,
    data: SponsoredData,
}

#[derive(CompositeTemplate, Debug, Default)]
#[template(resource = "/io/github/MedaiP90/Telegraph/ui/sponsored_message_row.ui")]
pub struct TelegraphSponsoredMessageRow {
    #[template_child]
    bubble: TemplateChild<gtk::Box>,
    #[template_child]
    content_box: TemplateChild<gtk::Box>,
    #[template_child]
    kind_label: TemplateChild<gtk::Label>,
    #[template_child]
    photo: TemplateChild<TelegraphAvatar>,
    #[template_child]
    title_label: TemplateChild<gtk::Label>,
    #[template_child]
    media_label: TemplateChild<gtk::Label>,
    #[template_child]
    text: TemplateChild<TelegraphFormattedText>,
    #[template_child]
    button: TemplateChild<gtk::Button>,
    shown: RefCell<Option<Shown>>,
    spoilers_revealed: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for TelegraphSponsoredMessageRow {
    const NAME: &'static str = "TelegraphSponsoredMessageRow";
    type Type = super::TelegraphSponsoredMessageRow;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        TelegraphAvatar::ensure_type();
        TelegraphFormattedText::ensure_type();
        klass.bind_template();
        klass.install_action("sponsored.open", None, |row, _, _| row.imp().open());
        klass.install_action("sponsored.about", None, |row, _, _| row.imp().show_about());
        klass.install_action("sponsored.report", None, |row, _, _| row.imp().report());
        klass.install_action("sponsored.hide", None, |row, _, _| {
            report::show_premium_info(row.upcast_ref());
        });
        // The text of the ad activates these two actions.
        klass.install_action("message.link-activated", None, |row, _, _| {
            row.imp().report_click();
        });
        klass.install_action("message.reveal-spoilers", None, |row, _, _| {
            row.imp().reveal_spoilers();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TelegraphSponsoredMessageRow {}
impl WidgetImpl for TelegraphSponsoredMessageRow {}
impl BinImpl for TelegraphSponsoredMessageRow {}

impl TelegraphSponsoredMessageRow {
    pub(super) fn show(&self, session: &Session, chat_id: i64, data: &SponsoredData) -> String {
        let is_new = self.shown().is_none_or(|shown| shown.data != *data);
        if is_new {
            self.spoilers_revealed.set(false);
        }
        self.shown.replace(Some(Shown {
            session: session.clone(),
            chat_id,
            data: data.clone(),
        }));
        if is_new {
            self.show_data(session, data);
        }
        let label = accessible_label(data, self.spoilers_revealed.get());
        self.bubble
            .update_property(&[gtk::accessible::Property::Label(&label)]);
        label
    }

    pub(super) fn text_area(&self) -> Option<(i64, gtk::Widget)> {
        let id = self.shown.borrow().as_ref()?.data.message_id;
        Some((id, self.content_box.get().upcast()))
    }

    fn show_data(&self, session: &Session, data: &SponsoredData) {
        self.kind_label.set_label(&if data.is_recommended {
            gettext("Recommended")
        } else {
            gettext("Ad")
        });
        self.photo.set_visible(data.photo_file_id != 0);
        if data.photo_file_id != 0 {
            self.photo
                .show_named_photo(session, &data.title, data.photo_file_id);
        }
        self.title_label.set_label(&data.title);
        self.title_label.set_css_classes(&[
            "message-sender",
            "heading",
            accent_class(data.accent_color_id),
        ]);
        let media = data.media.as_ref().map(|media| summary_text(media, false));
        self.media_label.set_visible(media.is_some());
        self.media_label.set_label(&media.unwrap_or_default());
        self.show_text(data);
        self.button.set_label(&data.button_text);
        self.button.set_visible(!data.url.is_empty());
        let has_info = !about_text(data).is_empty();
        let row = self.obj();
        row.action_set_enabled("sponsored.about", has_info);
        row.action_set_enabled("sponsored.report", data.can_be_reported);
    }

    fn show_text(&self, data: &SponsoredData) {
        let blocks = to_blocks(&data.text);
        self.text.set_visible(!blocks.is_empty());
        // All quotes are expanded: the view counts only when the entire text shows.
        self.text
            .set_blocks(&blocks, self.spoilers_revealed.get(), u64::MAX);
    }

    fn reveal_spoilers(&self) {
        self.spoilers_revealed.set(true);
        if let Some(shown) = self.shown() {
            self.show_text(&shown.data);
        }
    }

    fn open(&self) {
        let Some(shown) = self.shown() else {
            return;
        };
        self.report_click();
        let url = &shown.data.url;
        if let Some(name) = public_username(url) {
            if let Err(error) = self
                .obj()
                .activate_action("win.open-username", Some(&name.to_variant()))
            {
                tracing::debug!("cannot open the sponsor: {error}");
            }
        } else {
            // TODO(M8): open other `t.me` links in the application.
            self.text.open_url(url, !opens_without_confirmation(url));
        }
    }

    fn report_click(&self) {
        let Some(shown) = self.shown() else {
            return;
        };
        let client = shown.session.client();
        let (chat_id, message_id) = (shown.chat_id, shown.data.message_id);
        glib::spawn_future_local(async move {
            // The failure is in the log. The user does not need to know it.
            let _ =
                run_on_runtime(
                    async move { client.click_sponsored_message(chat_id, message_id).await },
                )
                .await;
        });
    }

    fn show_about(&self) {
        let Some(shown) = self.shown() else {
            return;
        };
        let body = about_text(&shown.data);
        report::show_info(self.obj().upcast_ref(), &gettext("About This Ad"), &body);
    }

    fn report(&self) {
        if let Some(shown) = self.shown() {
            report::start(
                self.obj().upcast_ref(),
                shown.session,
                shown.chat_id,
                shown.data.message_id,
            );
        }
    }

    /// Returns a copy, so that no borrow stays while signals run.
    fn shown(&self) -> Option<Shown> {
        self.shown.borrow().clone()
    }
}

/// Returns the information about the sponsor and the message. Empty if there is none.
fn about_text(data: &SponsoredData) -> String {
    [&data.sponsor_info, &data.additional_info]
        .into_iter()
        .filter(|text| !text.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn accessible_label(data: &SponsoredData, spoilers_revealed: bool) -> String {
    let hidden = (!spoilers_revealed).then(|| gettext("spoiler"));
    let media = data.media.as_ref().map(|media| summary_text(media, false));
    let body = plain_text(&to_blocks(&data.text), hidden.as_deref());
    let text = media
        .into_iter()
        .chain([body])
        .collect::<Vec<_>>()
        .join(", ");
    let label = if data.is_recommended {
        gettext("Recommended from {sponsor}: {text}")
    } else {
        gettext("Ad from {sponsor}: {text}")
    };
    // The text goes last: it can contain a placeholder.
    label
        .replace("{sponsor}", &data.title)
        .replace("{text}", &text)
}
