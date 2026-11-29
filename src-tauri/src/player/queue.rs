//! The local play queue. It belongs to the local-library section only;
//! streaming services get their own queues in later phases.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// Unique per queue slot (the same track can be queued twice).
    pub entry_id: u64,
    pub track_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

/// Queue in play order. Shuffle reorders the *upcoming* entries in place
/// (so what you see is what plays) and restores the original order when turned off.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    entries: Vec<Entry>,
    current: Option<usize>,
    shuffle: bool,
    repeat: Repeat,
    /// Order before shuffling (entry ids), used to un-shuffle.
    unshuffled: Vec<u64>,
    next_id: u64,
    /// Bumped on every change, so listeners can tell when to refresh.
    #[serde(skip)]
    version: u64,
}

impl Queue {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }
    pub fn current(&self) -> Option<Entry> {
        self.current.map(|i| self.entries[i])
    }
    pub fn shuffle(&self) -> bool {
        self.shuffle
    }
    pub fn repeat(&self) -> Repeat {
        self.repeat
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn make(&mut self, tracks: &[i64]) -> Vec<Entry> {
        tracks
            .iter()
            .map(|&track_id| {
                self.next_id += 1;
                Entry { entry_id: self.next_id, track_id }
            })
            .collect()
    }

    fn changed(&mut self) {
        self.version += 1;
    }

    /// Replace the queue and make `start` current. With shuffle on, `start` plays first.
    pub fn set(&mut self, tracks: &[i64], start: usize) -> Option<Entry> {
        self.entries = self.make(tracks);
        self.current = (!self.entries.is_empty()).then(|| start.min(self.entries.len() - 1));
        self.unshuffled = self.entries.iter().map(|e| e.entry_id).collect();
        if self.shuffle {
            self.shuffle_upcoming(true);
        }
        self.changed();
        self.current()
    }

    pub fn append(&mut self, tracks: &[i64]) {
        let new = self.make(tracks);
        self.unshuffled.extend(new.iter().map(|e| e.entry_id));
        self.entries.extend(new);
        self.changed();
    }

    /// Insert right after the current entry.
    pub fn play_next(&mut self, tracks: &[i64]) {
        let new = self.make(tracks);
        let at = self.current.map_or(0, |i| i + 1);
        let cur_id = self.current().map(|e| e.entry_id);
        let pos = cur_id.and_then(|id| self.unshuffled.iter().position(|x| *x == id)).map_or(0, |p| p + 1);
        for (k, e) in new.iter().enumerate() {
            self.unshuffled.insert(pos + k, e.entry_id);
        }
        self.entries.splice(at..at, new);
        self.changed();
    }

    pub fn remove(&mut self, entry_ids: &[u64]) {
        let cur_id = self.current().map(|e| e.entry_id);
        let cur_idx = self.current;
        let removed_before_current =
            cur_idx.map_or(0, |ci| self.entries[..ci].iter().filter(|e| entry_ids.contains(&e.entry_id)).count());
        self.entries.retain(|e| !entry_ids.contains(&e.entry_id));
        self.unshuffled.retain(|id| !entry_ids.contains(id));
        self.current = match (cur_idx, cur_id) {
            // Removing the current entry: the following one becomes current (not auto-played).
            (Some(i), Some(id)) if entry_ids.contains(&id) => {
                let ni = i - removed_before_current;
                (ni < self.entries.len()).then_some(ni)
            }
            (Some(i), _) => Some(i - removed_before_current),
            _ => None,
        };
        self.changed();
    }

    /// Move the entry at `from` to position `to`.
    pub fn move_entry(&mut self, from: usize, to: usize) {
        if from >= self.entries.len() || to >= self.entries.len() || from == to {
            return;
        }
        let e = self.entries.remove(from);
        self.entries.insert(to, e);
        if let Some(c) = self.current {
            self.current = Some(if c == from {
                to
            } else if from < c && to >= c {
                c - 1
            } else if from > c && to <= c {
                c + 1
            } else {
                c
            });
        }
        // A manual move defines the new order, also for un-shuffling.
        self.unshuffled = self.entries.iter().map(|e| e.entry_id).collect();
        self.changed();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.unshuffled.clear();
        self.current = None;
        self.changed();
    }

    pub fn jump(&mut self, entry_id: u64) -> Option<Entry> {
        self.current = Some(self.entries.iter().position(|e| e.entry_id == entry_id)?);
        self.changed();
        self.current()
    }

    /// Mark `entry_id` as current (the engine reports it as audible).
    pub fn set_current(&mut self, entry_id: u64) -> bool {
        match self.entries.iter().position(|e| e.entry_id == entry_id) {
            Some(i) if self.current != Some(i) => {
                self.current = Some(i);
                self.changed();
                true
            }
            _ => false,
        }
    }

    /// What plays automatically after the current entry (honours repeat).
    pub fn peek_auto_next(&self) -> Option<Entry> {
        let i = self.current?;
        match self.repeat {
            Repeat::One => Some(self.entries[i]),
            Repeat::All => Some(self.entries[(i + 1) % self.entries.len()]),
            Repeat::Off => self.entries.get(i + 1).copied(),
        }
    }

    /// User pressed Next: always moves on (repeat-one doesn't trap the user).
    #[allow(clippy::should_implement_trait)] // the Next button, not an iterator
    pub fn next(&mut self) -> Option<Entry> {
        let i = self.current?;
        let n = if i + 1 < self.entries.len() {
            i + 1
        } else if self.repeat != Repeat::Off {
            0
        } else {
            return None;
        };
        self.current = Some(n);
        self.changed();
        self.current()
    }

    pub fn previous(&mut self) -> Option<Entry> {
        let i = self.current?;
        let p = if i > 0 {
            i - 1
        } else if self.repeat != Repeat::Off {
            self.entries.len() - 1
        } else {
            return self.current();
        };
        self.current = Some(p);
        self.changed();
        self.current()
    }

    pub fn set_repeat(&mut self, r: Repeat) {
        self.repeat = r;
        self.changed();
    }

    pub fn set_shuffle(&mut self, on: bool) {
        if on == self.shuffle {
            return;
        }
        self.shuffle = on;
        if on {
            self.unshuffled = self.entries.iter().map(|e| e.entry_id).collect();
            self.shuffle_upcoming(false);
        } else {
            // Restore the remembered order; anything unknown goes to the end.
            let pos = |id: u64| self.unshuffled.iter().position(|x| *x == id).unwrap_or(usize::MAX);
            let cur_id = self.current().map(|e| e.entry_id);
            let mut sorted = self.entries.clone();
            sorted.sort_by_key(|e| pos(e.entry_id));
            self.entries = sorted;
            self.current = cur_id.and_then(|id| self.entries.iter().position(|e| e.entry_id == id));
        }
        self.changed();
    }

    /// Shuffle the entries after the current one. With `whole`, the current entry
    /// moves to the front and everything else is shuffled.
    fn shuffle_upcoming(&mut self, whole: bool) {
        let Some(c) = self.current else { return };
        if whole {
            let cur = self.entries.remove(c);
            self.entries.insert(0, cur);
            self.current = Some(0);
        }
        let start = self.current.map_or(0, |i| i + 1);
        fisher_yates(&mut self.entries[start..]);
    }
}

/// Fisher–Yates with a small xorshift RNG seeded from the clock (no extra dependency).
fn fisher_yates<T>(v: &mut [T]) {
    let mut x =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0x9E37_79B9, |d| d.as_nanos() as u64)
            | 1;
    for i in (1..v.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.swap(i, (x % (i as u64 + 1)) as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(q: &Queue) -> Vec<i64> {
        q.entries().iter().map(|e| e.track_id).collect()
    }

    #[test]
    fn plays_in_order_and_stops_at_the_end() {
        let mut q = Queue::default();
        assert_eq!(q.set(&[1, 2, 3], 0).unwrap().track_id, 1);
        assert_eq!(q.peek_auto_next().unwrap().track_id, 2);
        q.next();
        q.next();
        assert_eq!(q.current().unwrap().track_id, 3);
        assert_eq!(q.peek_auto_next(), None);
        assert_eq!(q.next(), None);
    }

    #[test]
    fn repeat_modes() {
        let mut q = Queue::default();
        q.set(&[1, 2], 1);
        q.set_repeat(Repeat::All);
        assert_eq!(q.peek_auto_next().unwrap().track_id, 1);
        q.set_repeat(Repeat::One);
        assert_eq!(q.peek_auto_next().unwrap().track_id, 2);
        // Manual next still moves on, even in repeat-one.
        assert_eq!(q.next().unwrap().track_id, 1);
        assert_eq!(q.previous().unwrap().track_id, 2);
    }

    #[test]
    fn play_next_and_append() {
        let mut q = Queue::default();
        q.set(&[1, 2, 3], 0);
        q.play_next(&[9, 8]);
        q.append(&[7]);
        assert_eq!(ids(&q), [1, 9, 8, 2, 3, 7]);
    }

    #[test]
    fn removing_entries_keeps_current_correct() {
        let mut q = Queue::default();
        q.set(&[1, 2, 3, 4], 2);
        let e = q.entries().to_vec();
        q.remove(&[e[0].entry_id]);
        assert_eq!(q.current().unwrap().track_id, 3);
        q.remove(&[e[2].entry_id]); // remove the current one
        assert_eq!(q.current().unwrap().track_id, 4);
        q.remove(&[e[3].entry_id]);
        assert_eq!(q.current(), None);
    }

    #[test]
    fn moving_entries_tracks_current() {
        let mut q = Queue::default();
        q.set(&[1, 2, 3, 4], 1); // current = 2
        q.move_entry(0, 3); // 2 3 4 1
        assert_eq!(q.current().unwrap().track_id, 2);
        assert_eq!(q.current_index(), Some(0));
        q.move_entry(0, 2); // 3 4 2 1
        assert_eq!(q.current_index(), Some(2));
    }

    #[test]
    fn shuffle_keeps_current_and_restores_order() {
        let mut q = Queue::default();
        let tracks: Vec<i64> = (1..=50).collect();
        q.set(&tracks, 9);
        q.set_shuffle(true);
        assert_eq!(q.current().unwrap().track_id, 10, "current never changes");
        assert_eq!(q.current_index(), Some(9), "history before current untouched");
        assert_ne!(ids(&q)[10..], tracks[10..], "upcoming shuffled");
        let mut sorted = ids(&q);
        sorted.sort();
        assert_eq!(sorted, tracks, "nothing lost or duplicated");

        q.set_shuffle(false);
        assert_eq!(ids(&q), tracks);
        assert_eq!(q.current().unwrap().track_id, 10);
    }

    #[test]
    fn starting_with_shuffle_on_plays_the_chosen_track_first() {
        let mut q = Queue::default();
        q.set_shuffle(true);
        let first = q.set(&(1..=20).collect::<Vec<_>>(), 7).unwrap();
        assert_eq!(first.track_id, 8);
        assert_eq!(q.current_index(), Some(0));
    }

    #[test]
    fn version_changes_on_edit() {
        let mut q = Queue::default();
        let v = q.version();
        q.append(&[1]);
        assert!(q.version() > v);
    }
}
