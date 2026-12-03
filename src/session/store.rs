// SPDX-License-Identifier: GPL-3.0-or-later

//! Objects of one kind, keyed by their `TDLib` identifier.

use std::cell::RefCell;
use std::collections::HashMap;

/// Keeps one object for each ID. An object is never replaced, so its bindings stay valid.
#[derive(Debug)]
pub(super) struct Store<T>(RefCell<HashMap<i64, T>>);

impl<T> Default for Store<T> {
    fn default() -> Self {
        Self(RefCell::default())
    }
}

/// `T` is a `GObject`, so a clone is a new reference to the same object.
impl<T: Clone> Store<T> {
    pub(super) fn get(&self, id: i64) -> Option<T> {
        self.0.borrow().get(&id).cloned()
    }

    /// Returns the object of the ID. `create` makes it if the store does not have it.
    ///
    /// The store is not borrowed when this returns, so the caller can change the object.
    pub(super) fn get_or_insert_with(&self, id: i64, create: impl FnOnce() -> T) -> T {
        self.0.borrow_mut().entry(id).or_insert_with(create).clone()
    }

    /// Returns all objects, in no special order.
    pub(super) fn values(&self) -> Vec<T> {
        self.0.borrow().values().cloned().collect()
    }

    pub(super) fn len(&self) -> usize {
        self.0.borrow().len()
    }

    pub(super) fn clear(&self) {
        // The map drops after the borrow ends: a dropped object can run handlers.
        drop(self.0.take());
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;

    #[test]
    fn get_or_insert_keeps_the_first_object() {
        let store = Store::default();
        let first = store.get_or_insert_with(1, || Rc::new("first"));
        let second = store.get_or_insert_with(1, || Rc::new("second"));
        assert!(Rc::ptr_eq(&first, &second));
        assert_eq!(store.len(), 1);
        assert!(store.get(2).is_none());
        store.clear();
        assert!(store.get(1).is_none());
    }
}
