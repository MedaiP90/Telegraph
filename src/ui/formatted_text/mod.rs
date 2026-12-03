// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphFormattedText` widget: the paragraphs, code blocks, and quotes of a text.

mod imp;
mod links;
mod spoiler_label;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{glib, pango};
use telegraph_core::{Block, Link, LinkRange, Span, to_pango_markup};

use self::spoiler_label::SpoilerLabel;

/// Lines of an expandable quote while it is collapsed.
const COLLAPSED_LINES: usize = 3;

glib::wrapper! {
    /// A vertical box with one widget for each block of a text.
    ///
    /// It activates the actions `message.reveal-spoilers`, `chat.show-toast`,
    /// `win.open-username`, and `win.open-user`.
    pub struct TelegraphFormattedText(ObjectSubclass<imp::TelegraphFormattedText>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl TelegraphFormattedText {
    /// Shows the blocks. Equal values keep the widgets and the selection of the user.
    pub fn set_blocks(&self, blocks: &[Block], reveal_spoilers: bool) {
        let imp = self.imp();
        let shown = (blocks.to_vec(), reveal_spoilers);
        if *imp.shown.borrow() == shown {
            return;
        }
        imp.shown.replace(shown);
        while let Some(child) = self.first_child() {
            self.remove(&child);
        }
        for block in blocks {
            self.append(&self.block_widget(block, reveal_spoilers));
        }
    }

    /// Returns the label of the last block, if that block is a paragraph.
    pub fn last_paragraph(&self) -> Option<gtk::Label> {
        self.last_child().and_downcast::<SpoilerLabel>()?.label()
    }

    fn block_widget(&self, block: &Block, reveal: bool) -> gtk::Widget {
        match block {
            Block::Paragraph(spans) => self.paragraph(spans, reveal).upcast(),
            Block::Pre { language, text } => code_block(language, text).upcast(),
            Block::Quote { expandable, blocks } => self.quote(*expandable, blocks, reveal).upcast(),
        }
    }

    fn paragraph(&self, spans: &[Span], reveal: bool) -> SpoilerLabel {
        let mut spans = spans.to_vec();
        if reveal {
            for span in &mut spans {
                span.style.spoiler = false;
            }
        }
        let (markup, links) = to_pango_markup(&spans);
        let hidden: Vec<_> = links
            .iter()
            .filter(|link| link.link == Link::Spoiler)
            .map(|link| link.range.clone())
            .collect();
        let label = text_label();
        // A selection can copy the hidden text.
        label.set_selectable(hidden.is_empty());
        label.set_markup(&markup);
        self.connect_links(&label, links);
        SpoilerLabel::new(&label, hidden)
    }

    fn connect_links(&self, label: &gtk::Label, links: Vec<LinkRange>) {
        label.connect_activate_link(glib::clone!(
            #[weak(rename_to = text)]
            self,
            #[upgrade_or]
            glib::Propagation::Stop,
            move |_, href| {
                links::activate(&text, &links, href);
                glib::Propagation::Stop
            }
        ));
    }

    fn quote(&self, expandable: bool, blocks: &[Block], reveal: bool) -> gtk::Box {
        let quote = gtk::Box::new(gtk::Orientation::Vertical, 4);
        quote.add_css_class("quote");
        let widgets: Vec<gtk::Widget> = blocks
            .iter()
            .map(|block| self.block_widget(block, reveal))
            .collect();
        for widget in &widgets {
            quote.append(widget);
        }
        if expandable {
            quote.append(&expand_button(widgets));
        }
        quote
    }
}

/// Returns a copy of the layout of the label, wrapped at the width in pixels. -1 is no
/// limit. The copy keeps the styles, which change the size of the text.
pub fn wrapped_layout(label: &gtk::Label, width: i32) -> pango::Layout {
    let layout = label.layout().copy();
    layout.set_width(if width >= 0 {
        width.saturating_mul(pango::SCALE)
    } else {
        -1
    });
    layout
}

fn text_label() -> gtk::Label {
    gtk::Label::builder()
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .xalign(0.0)
        .yalign(0.0)
        .build()
}

// ponytail: the button also shows for a quote that already fits. Hide it from the layout
// of the paragraph if users report it.
/// Shows only the first lines of the first block until the user asks for all of it.
fn expand_button(widgets: Vec<gtk::Widget>) -> gtk::ToggleButton {
    let button = gtk::ToggleButton::builder()
        .halign(gtk::Align::Start)
        .css_classes(["flat", "caption"])
        .build();
    let apply = move |button: &gtk::ToggleButton| {
        let expanded = button.is_active();
        button.set_label(&if expanded {
            gettext("Show Less")
        } else {
            gettext("Show More")
        });
        for (index, widget) in widgets.iter().enumerate() {
            widget.set_visible(expanded || index == 0);
            if let Some(paragraph) = widget.downcast_ref::<SpoilerLabel>() {
                paragraph.set_max_lines((!expanded).then_some(COLLAPSED_LINES));
            }
        }
    };
    apply(&button);
    button.connect_toggled(apply);
    button
}

fn code_block(language: &str, code: &str) -> gtk::Box {
    let name = gtk::Label::builder()
        .label(language)
        .ellipsize(pango::EllipsizeMode::End)
        .hexpand(true)
        .xalign(0.0)
        .css_classes(["caption-heading", "dim-label"])
        .build();
    let copy = gtk::Button::builder()
        .icon_name("edit-copy-symbolic")
        .tooltip_text(gettext("Copy Code"))
        .css_classes(["flat", "circular"])
        .build();
    let text = code.to_owned();
    copy.connect_clicked(move |button| button.clipboard().set_text(&text));
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    header.append(&name);
    header.append(&copy);

    let label = text_label();
    label.set_selectable(true);
    label.set_label(&code.replace('\0', ""));
    label.add_css_class("monospace");

    let block = gtk::Box::new(gtk::Orientation::Vertical, 0);
    block.add_css_class("code-block");
    block.append(&header);
    block.append(&label);
    block
}
