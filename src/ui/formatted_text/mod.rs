// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphFormattedText` widget: the paragraphs, code blocks, and quotes of a text.

mod clip;
mod imp;
mod links;

pub(crate) use links::open_url;
mod quote;
mod spoiler_label;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{glib, pango};
use telegraph_core::{Block, Link, LinkRange, Span, to_pango_markup};

use self::quote::Quote;
use self::spoiler_label::SpoilerLabel;
use crate::ui::composer::Selection;

/// Marks the labels that show text of the message.
const TEXT_CLASS: &str = "formatted-text";

glib::wrapper! {
    /// A vertical box with one widget for each block of a text.
    ///
    /// It activates the actions `message.reveal-spoilers`, `message.set-quote-expanded`,
    /// `chat.show-toast`, `win.open-username`, and `win.open-user`.
    pub struct TelegraphFormattedText(ObjectSubclass<imp::TelegraphFormattedText>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl TelegraphFormattedText {
    /// Shows the blocks. Equal values keep the widgets and the selection of the user.
    ///
    /// Bit `n` of `expanded_quotes` expands the expandable quote number `n`.
    pub fn set_blocks(&self, blocks: &[Block], reveal_spoilers: bool, expanded_quotes: u64) {
        let imp = self.imp();
        let shown = (blocks.to_vec(), reveal_spoilers);
        if *imp.shown.borrow() != shown {
            imp.shown.replace(shown);
            self.build(blocks, reveal_spoilers);
        }
        for (index, quote) in imp.expandable_quotes.borrow().iter().enumerate() {
            quote.set_expanded(has_bit(expanded_quotes, index));
        }
    }

    /// Opens a web address, after a question if `ask` is set.
    pub fn open_url(&self, url: &str, ask: bool) {
        links::open_url(self.upcast_ref(), url, ask);
    }

    /// Stops the copy of the text, for a chat with protected content. Call it before
    /// `set_blocks`.
    pub fn set_protected(&self, protected: bool) {
        if self.imp().is_protected.replace(protected) != protected {
            // The next `set_blocks` builds the widgets again.
            self.imp().shown.take();
        }
    }

    /// Returns the text that the user selected inside one label.
    pub fn selection(&self) -> Option<Selection> {
        let mut before = String::new();
        for label in text_labels(self.upcast_ref()) {
            let text = label.text();
            let Some((start, end)) = label.selection_bounds().filter(|(a, b)| a != b) else {
                before.push_str(&text);
                continue;
            };
            let start = usize::try_from(start).unwrap_or_default();
            let length = usize::try_from(end)
                .unwrap_or_default()
                .saturating_sub(start);
            before.extend(text.chars().take(start));
            let selected = text.chars().skip(start).take(length).collect();
            return Some(Selection { before, selected });
        }
        None
    }

    /// Returns the label of the last block, if that block is a paragraph.
    pub fn last_paragraph(&self) -> Option<gtk::Label> {
        self.last_child().and_downcast::<SpoilerLabel>()?.label()
    }

    fn build(&self, blocks: &[Block], reveal: bool) {
        self.imp().expandable_quotes.borrow_mut().clear();
        while let Some(child) = self.first_child() {
            self.remove(&child);
        }
        for block in blocks {
            self.append(&self.block_widget(block, reveal));
        }
    }

    fn block_widget(&self, block: &Block, reveal: bool) -> gtk::Widget {
        match block {
            Block::Paragraph(spans) => self.paragraph(spans, reveal).upcast(),
            Block::Pre { language, text } => {
                code_block(language, text, self.imp().is_protected.get()).upcast()
            }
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
        label.set_selectable(hidden.is_empty() && !self.imp().is_protected.get());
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

    fn quote(&self, expandable: bool, blocks: &[Block], reveal: bool) -> Quote {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
        for block in blocks {
            content.append(&self.block_widget(block, reveal));
        }
        let quote = if expandable {
            self.expandable_quote(&content)
        } else {
            Quote::new(&content)
        };
        quote.add_css_class("quote");
        quote
    }

    /// The message keeps the state, so that new widgets show it again.
    fn expandable_quote(&self, content: &gtk::Box) -> Quote {
        let mut quotes = self.imp().expandable_quotes.borrow_mut();
        let index = u32::try_from(quotes.len()).unwrap_or(u32::MAX);
        let quote = Quote::expandable(content, move |quote, expanded| {
            let state = (index, expanded).to_variant();
            // Text outside a message has no such action. The quote then keeps its state.
            let _ = quote.activate_action("message.set-quote-expanded", Some(&state));
        });
        quotes.push(quote.clone());
        quote
    }
}

/// Returns what the user reads after a try to copy protected content.
pub fn protected_content_message() -> String {
    gettext("You cannot copy messages in this chat.")
}

fn has_bit(bits: u64, index: usize) -> bool {
    u32::try_from(index)
        .ok()
        .and_then(|index| bits.checked_shr(index))
        .is_some_and(|bits| bits & 1 == 1)
}

fn text_label() -> gtk::Label {
    gtk::Label::builder()
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .xalign(0.0)
        .yalign(0.0)
        .css_classes([TEXT_CLASS])
        .build()
}

/// Returns the text labels below the widget, in the order of the text.
fn text_labels(widget: &gtk::Widget) -> Vec<gtk::Label> {
    let children = std::iter::successors(widget.first_child(), gtk::Widget::next_sibling);
    children
        .flat_map(|child| match child.downcast::<gtk::Label>() {
            Ok(label) if label.has_css_class(TEXT_CLASS) => vec![label],
            Ok(_) => Vec::new(),
            Err(child) => text_labels(&child),
        })
        .collect()
}

fn code_block(language: &str, code: &str, is_protected: bool) -> gtk::Box {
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
    copy.connect_clicked(move |button| {
        if is_protected {
            let toast = protected_content_message().to_variant();
            if let Err(error) = button.activate_action("chat.show-toast", Some(&toast)) {
                tracing::debug!("cannot show the toast: {error}");
            }
        } else {
            button.clipboard().set_text(&text);
        }
    });
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    header.append(&name);
    header.append(&copy);

    let label = text_label();
    label.set_selectable(!is_protected);
    label.set_label(&code.replace('\0', ""));
    label.add_css_class("monospace");

    let block = gtk::Box::new(gtk::Orientation::Vertical, 0);
    block.add_css_class("code-block");
    block.append(&header);
    block.append(&label);
    block
}
