// SPDX-License-Identifier: GPL-3.0-or-later

//! Collects viewed messages, so that one request reads many of them.

use std::collections::BTreeSet;
use std::mem;
use std::time::Duration;

/// Time from the first message of a batch to its request.
pub(super) const BATCH_DELAY: Duration = Duration::from_millis(500);

/// The viewed message IDs that wait for the next request.
#[derive(Debug, Default)]
pub(super) struct ReadBatch(BTreeSet<i64>);

impl ReadBatch {
    /// Adds the IDs. Returns `true` if they start a batch. Then call `take` after
    /// [`BATCH_DELAY`].
    pub(super) fn add(&mut self, ids: impl IntoIterator<Item = i64>) -> bool {
        let was_empty = self.0.is_empty();
        self.0.extend(ids);
        was_empty && !self.0.is_empty()
    }

    /// Returns the IDs, the oldest first, and empties the batch.
    pub(super) fn take(&mut self) -> Vec<i64> {
        mem::take(&mut self.0).into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_ids_start_a_batch() {
        let mut batch = ReadBatch::default();
        assert!(!batch.add([]));
        assert!(batch.add([2, 1]));
        assert!(!batch.add([3]));
    }

    #[test]
    fn a_batch_gives_each_id_one_time() {
        let mut batch = ReadBatch::default();
        batch.add([2, 1]);
        batch.add([2, 3]);
        assert_eq!(batch.take(), [1, 2, 3]);
        assert_eq!(batch.take(), [] as [i64; 0]);
        assert!(batch.add([1]));
    }
}
