// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoded images that one account used last.

use std::cell::RefCell;
use std::fmt;
use std::num::NonZeroUsize;
use std::path::PathBuf;

use gtk::{gdk, gio};
use lru::LruCache;

// ponytail: fixed limit by count, about 26 MB for 160 px avatars. Limit by bytes if large
// images use this cache.
const CAPACITY: NonZeroUsize = NonZeroUsize::new(256).expect("the capacity is not zero");

/// Keeps textures by file ID, so that a recycled row does not decode its image again.
pub(super) struct TextureCache(RefCell<LruCache<i32, gdk::Texture>>);

impl Default for TextureCache {
    fn default() -> Self {
        Self(RefCell::new(LruCache::new(CAPACITY)))
    }
}

impl fmt::Debug for TextureCache {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TextureCache")
            .finish_non_exhaustive()
    }
}

impl TextureCache {
    pub(super) fn get(&self, file_id: i32) -> Option<gdk::Texture> {
        self.0.borrow_mut().get(&file_id).cloned()
    }

    /// Decodes the image on a worker thread and keeps it. `None` if the image cannot load.
    pub(super) async fn load(&self, file_id: i32, path: PathBuf) -> Option<gdk::Texture> {
        if let Some(texture) = self.get(file_id) {
            return Some(texture);
        }
        // The cell is not borrowed across this await.
        match gio::spawn_blocking(move || gdk::Texture::from_filename(path)).await {
            Ok(Ok(texture)) => {
                self.0.borrow_mut().put(file_id, texture.clone());
                Some(texture)
            }
            Ok(Err(_)) => {
                // The error text is not logged: it has the path of a user file.
                tracing::warn!("cannot decode an image");
                None
            }
            Err(_) => {
                tracing::warn!("internal error: the decode thread panicked");
                None
            }
        }
    }

    /// Forgets all textures. A new client gives other files the same IDs.
    pub(super) fn clear(&self) {
        self.0.borrow_mut().clear();
    }
}
