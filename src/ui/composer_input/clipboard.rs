// SPDX-License-Identifier: GPL-3.0-or-later

//! Copy and paste. Formats come only with text that Telegraph copied.

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use telegraph_core::ComposerDocument;

use super::tags;

/// Clipboard type of a formatted text. The value is the JSON of a `TDLib` `formattedText`.
pub(super) const FORMATTED_TEXT_MIME: &str = "application/x-telegraph-formatted-text";

/// Puts the selection on the clipboard, with and without its formats.
pub(super) fn copy(view: &gtk::TextView) {
    let buffer = view.buffer();
    let Some((start, end)) = buffer.selection_bounds() else {
        return;
    };
    set_clipboard(&view.clipboard(), &tags::read(&buffer, &start, &end));
}

/// Puts the document on the clipboard, with and without its formats.
pub fn set_clipboard(clipboard: &gdk::Clipboard, document: &ComposerDocument) {
    let json = glib::Bytes::from_owned(document.to_clipboard_json());
    let content = gdk::ContentProvider::new_union(&[
        gdk::ContentProvider::for_bytes(FORMATTED_TEXT_MIME, &json),
        gdk::ContentProvider::for_value(&document.text().to_value()),
    ]);
    if let Err(error) = clipboard.set_content(Some(&content)) {
        tracing::warn!("cannot copy: {error}");
    }
}

/// Replaces the selection with the text of the clipboard.
pub(super) fn paste(view: &gtk::TextView) {
    glib::spawn_future_local(glib::clone!(
        #[weak]
        view,
        async move {
            match clipboard_document(&view.clipboard()).await {
                Ok(Some(document)) => replace_selection(&view, &document),
                Ok(None) => {}
                Err(error) => tracing::debug!("cannot paste: {error}"),
            }
        }
    ));
}

async fn clipboard_document(
    clipboard: &gdk::Clipboard,
) -> Result<Option<ComposerDocument>, glib::Error> {
    if clipboard.formats().contain_mime_type(FORMATTED_TEXT_MIME) {
        let (stream, _) = clipboard
            .read_future(&[FORMATTED_TEXT_MIME], glib::Priority::DEFAULT)
            .await?;
        let output = gio::MemoryOutputStream::new_resizable();
        let flags =
            gio::OutputStreamSpliceFlags::CLOSE_SOURCE | gio::OutputStreamSpliceFlags::CLOSE_TARGET;
        output
            .splice_future(&stream, flags, glib::Priority::DEFAULT)
            .await?;
        return Ok(ComposerDocument::from_clipboard_json(
            &output.steal_as_bytes(),
        ));
    }
    let text = clipboard.read_text_future().await?;
    Ok(text.map(|text| ComposerDocument::new(text.into(), Vec::new())))
}

fn replace_selection(view: &gtk::TextView, document: &ComposerDocument) {
    let buffer = view.buffer();
    // One undo step.
    buffer.begin_user_action();
    buffer.delete_selection(true, view.is_editable());
    tags::insert_at_cursor(view, document);
    buffer.end_user_action();
    view.scroll_mark_onscreen(&buffer.get_insert());
}
