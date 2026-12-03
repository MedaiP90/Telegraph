// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphFile` model item: one `TDLib` file and its download state.

mod imp;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use telegraph_core::{Client, FileData, Runtime};

use super::notify::notify_changed;

glib::wrapper! {
    /// A file of one account. `Session::file` gives one shared object for each ID.
    pub struct TelegraphFile(ObjectSubclass<imp::TelegraphFile>);
}

impl TelegraphFile {
    /// Creates a file from its data.
    pub fn new(data: FileData) -> Self {
        let file: Self = glib::Object::new();
        file.imp().data.replace(data);
        file
    }

    /// Replaces the data and notifies the properties that changed.
    pub fn apply(&self, new: FileData) {
        let old = self.imp().data.replace(new);
        // The borrow ends before the handlers run.
        let _freeze = self.freeze_notify();
        let new = self.imp().data.borrow();
        notify_changed(
            self,
            &[
                ("id", old.id != new.id),
                ("size", old.size != new.size),
                (
                    "downloaded-size",
                    old.downloaded_size != new.downloaded_size,
                ),
                ("local-path", old.local_path != new.local_path),
                ("is-downloading", old.is_downloading != new.is_downloading),
                ("is-completed", old.is_completed != new.is_completed),
            ],
        );
    }

    /// Downloads the file if it is not complete. `priority` is from 1 (lowest) to 32.
    pub fn download(&self, client: Client, priority: i32) {
        if self.is_completed() {
            return;
        }
        let id = self.id();
        let file = self.downgrade();
        glib::spawn_future_local(async move {
            let result = Runtime::global()
                .spawn(async move { client.download_file(id, priority).await })
                .await;
            match result {
                Ok(Ok(data)) => {
                    if let Some(file) = file.upgrade() {
                        file.apply_response(data);
                    }
                }
                Ok(Err(error)) => tracing::warn!("cannot download a file: {error}"),
                Err(error) => tracing::warn!("download task failed: {error}"),
            }
        });
    }

    /// Applies the answer of a download request. `TDLib` does not send `updateFile` for a file
    /// that is already complete.
    fn apply_response(&self, data: FileData) {
        // An `updateFile` can arrive first: the older answer must not undo it.
        if !self.is_completed() {
            self.apply(data);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    fn data(downloaded_size: i64, is_completed: bool) -> FileData {
        FileData {
            id: 5,
            size: 10,
            downloaded_size,
            is_completed,
            ..FileData::default()
        }
    }

    #[test]
    fn apply_notifies_completion_one_time() {
        let file = TelegraphFile::new(data(0, false));
        let count = Rc::new(Cell::new(0));
        let counter = Rc::clone(&count);
        file.connect_is_completed_notify(move |_| counter.set(counter.get() + 1));

        file.apply(data(4, false));
        file.apply(data(10, true));
        file.apply(data(10, true));

        assert_eq!(count.get(), 1);
        assert_eq!(file.downloaded_size(), 10);
    }

    #[test]
    fn old_response_does_not_undo_a_completed_file() {
        let file = TelegraphFile::new(data(10, true));
        file.apply_response(data(0, false));
        assert!(file.is_completed());
    }
}
