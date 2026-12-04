// SPDX-License-Identifier: GPL-3.0-or-later

//! Gives a widget the image of a `TDLib` file: from the cache, from the disk, or after
//! its download.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::session::{Session, TelegraphFile};

/// Receives the image. It must not hold a strong reference to its widget.
type Show = Rc<dyn Fn(&gdk::Texture)>;

/// Loads one photo at a time. A new load or `cancel` drops the one before it, so that
/// a recycled widget never shows an old image.
#[derive(Debug, Default)]
pub(super) struct PhotoLoader {
    /// Number of the current load.
    current: Rc<Cell<u64>>,
    /// The file whose download the loader waits for.
    waiting: RefCell<Option<(TelegraphFile, glib::SignalHandlerId)>>,
}

impl PhotoLoader {
    /// Calls `show` with the image of the file, at once if it is already decoded.
    /// `priority` is the download priority, from 1 (lowest) to 32.
    pub(super) fn load(
        &self,
        session: &Session,
        file_id: i32,
        priority: i32,
        show: impl Fn(&gdk::Texture) + 'static,
    ) {
        self.cancel();
        if let Some(texture) = session.cached_texture(file_id) {
            show(&texture);
            return;
        }
        let request = Request {
            current: Rc::clone(&self.current),
            number: self.current.get(),
            show: Rc::new(show),
        };
        let file = session.file(file_id);
        if file.is_completed() {
            request.decode(session, &file);
            return;
        }
        let handler = file.connect_is_completed_notify(glib::clone!(
            // The session owns the file.
            #[weak]
            session,
            move |file| {
                if file.is_completed() {
                    request.decode(&session, file);
                }
            }
        ));
        self.waiting.replace(Some((file.clone(), handler)));
        file.download(session.client(), priority);
    }

    /// Stops the current load. Call it also on `dispose`: the file lives longer than
    /// the widget.
    pub(super) fn cancel(&self) {
        self.current.set(self.current.get() + 1);
        if let Some((file, handler)) = self.waiting.take() {
            file.disconnect(handler);
        }
    }
}

#[derive(Clone)]
struct Request {
    current: Rc<Cell<u64>>,
    number: u64,
    show: Show,
}

impl Request {
    /// Decodes the downloaded file and shows it, if no other load replaced this one.
    fn decode(&self, session: &Session, file: &TelegraphFile) {
        let request = self.clone();
        let session = session.clone();
        let file = file.clone();
        glib::spawn_future_local(async move {
            if let Some(texture) = session.load_texture(&file).await
                && request.current.get() == request.number
            {
                (request.show)(&texture);
            }
        });
    }
}
