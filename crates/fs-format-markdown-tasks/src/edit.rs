//! The writeback: the changes this package makes to a file, and nothing else.
//!
//! Pattern: Command list over the source map – every [`Edit`] replaces the bytes of ONE span (the box, the date); all other bytes
//! of the file are copied as they were, so a file without edits comes back byte for byte.

use crate::parse::{TaskFile, is_date};

/// One change to a task list file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Tick item `item` and set its end date (`None` keeps an existing date, or writes none).
    Tick {
        /// Index into [`TaskFile::items`].
        item: usize,
        /// The date as `YYYY-MM-DD`.
        date: Option<String>,
    },
    /// Untick item `item`; its end date goes with it.
    Untick {
        /// Index into [`TaskFile::items`].
        item: usize,
    },
}

/// Why a list of edits is refused (nothing of the file is written then).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditRefused {
    /// The edit names no item of the file.
    NoItem(usize),
    /// Two edits name the same item.
    Twice(usize),
    /// The date is not exactly `YYYY-MM-DD`; a line break or any other text would put more into the person's file.
    BadDate(usize),
    /// The item has no title: a box with nothing after it is not reliably a task item (a Markdown parser may read it as text), so an
    /// edit of it could change what the file means.
    EmptyTitle(usize),
}

/// Whether `date` is exactly `YYYY-MM-DD` (ten bytes, nothing after it).
pub(crate) fn whole_date(date: &str) -> bool {
    date.len() == 10 && is_date(date.as_bytes())
}

impl TaskFile {
    /// The file with `edits` applied; with no edit, exactly the bytes that were read.
    ///
    /// # Errors
    /// [`EditRefused`]: an edit names no item, two edits name one item, or a date is not exactly `YYYY-MM-DD`.
    pub fn rewritten(&self, edits: &[Edit]) -> Result<Vec<u8>, EditRefused> {
        let mut cuts: Vec<(usize, usize, String)> = Vec::new();
        let mut seen = Vec::new();
        for edit in edits {
            let (at, tick, date) = match edit {
                Edit::Tick { item, date } => (*item, true, date.as_deref()),
                Edit::Untick { item } => (*item, false, None),
            };
            let item = self.items().get(at).ok_or(EditRefused::NoItem(at))?;
            if seen.contains(&at) {
                return Err(EditRefused::Twice(at));
            }
            if item.title.is_empty() {
                return Err(EditRefused::EmptyTitle(at));
            }
            if date.is_some_and(|d| !whole_date(d)) {
                return Err(EditRefused::BadDate(at));
            }
            seen.push(at);
            if tick {
                cuts.push((item.marker.start, item.marker.end, "[x]".to_owned()));
                match (date, &item.date) {
                    (Some(d), Some(old)) => cuts.push((old.start, old.end, d.to_owned())),
                    (Some(d), None) => {
                        cuts.push((item.marker.end, item.marker.end, format!(" {d}")));
                    }
                    (None, _) => {}
                }
            } else {
                cuts.push((item.marker.start, item.marker.end, "[ ]".to_owned()));
                if item.date.is_some() {
                    cuts.push((item.marker.end, item.title.start, " ".to_owned()));
                }
            }
        }
        cuts.sort_by_key(|c| (c.0, c.1));
        let mut out = Vec::with_capacity(self.bytes.len());
        let mut at = 0;
        for (from, to, text) in cuts {
            out.extend_from_slice(&self.bytes[at..from]);
            out.extend_from_slice(text.as_bytes());
            at = to;
        }
        out.extend_from_slice(&self.bytes[at..]);
        Ok(out)
    }
}
