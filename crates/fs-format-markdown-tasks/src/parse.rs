//! The source map: the bytes of the file and the spans of its task items.
//!
//! Pattern: Memento – the file as it was read, with the places of the parts that can change; nothing else of it is copied or
//! rebuilt. The parser is `pulldown-cmark` (foreign code, used as it is); a `- [ ]` inside a code fence or an HTML block is no
//! item because the parser says so.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// How deep items may nest; deeper is refused (a bound, not a style).
pub const MAX_DEPTH: usize = 16;

/// Why a file cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// The bytes are not UTF-8 text.
    NotText,
    /// Items nest deeper than [`MAX_DEPTH`].
    TooDeep,
}

/// One task item of the file, by spans of the bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The item this one is nested in (the nearest enclosing TASK item); `None` at the top.
    pub parent: Option<usize>,
    /// Nesting depth, 0 at the top.
    pub depth: usize,
    /// Whether the box is ticked.
    pub done: bool,
    /// The bytes of the box (`[ ]` or `[x]`).
    pub marker: Range<usize>,
    /// The bytes of the end date after a ticked box (`2026-12-23`), when there is one.
    pub date: Option<Range<usize>>,
    /// The bytes of the title: the rest of the first line, without the trailing blanks.
    pub title: Range<usize>,
}

/// A task list file with its source map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskFile {
    pub(crate) bytes: Vec<u8>,
    items: Vec<Item>,
}

struct Open {
    /// The task item this list item is (set when its box is seen).
    slot: Option<usize>,
    /// The nearest enclosing TASK item, taken from the frame above when the item starts (so the lookup costs nothing per level).
    nearest: Option<usize>,
}

impl TaskFile {
    /// Reads a file.
    ///
    /// # Errors
    /// [`Unreadable::NotText`] for bytes that are not UTF-8, [`Unreadable::TooDeep`] for nesting beyond [`MAX_DEPTH`].
    pub fn parse(bytes: &[u8]) -> Result<Self, Unreadable> {
        let text = std::str::from_utf8(bytes).map_err(|_| Unreadable::NotText)?;
        let mut items: Vec<Item> = Vec::new();
        let mut open: Vec<Open> = Vec::new();
        let parser = Parser::new_ext(text, Options::ENABLE_TASKLISTS).into_offset_iter();
        for (event, range) in parser {
            match event {
                Event::Start(Tag::Item) => {
                    let nearest = open.last().and_then(|o| o.slot.or(o.nearest));
                    open.push(Open {
                        slot: None,
                        nearest,
                    });
                }
                Event::TaskListMarker(done) => {
                    let parent = open.last().and_then(|o| o.nearest);
                    let depth = parent.map_or(0, |p| items[p].depth + 1);
                    if depth >= MAX_DEPTH {
                        return Err(Unreadable::TooDeep);
                    }
                    let item = describe(text, range, done, parent, depth);
                    if let Some(top) = open.last_mut() {
                        top.slot = Some(items.len());
                    }
                    items.push(item);
                }
                Event::End(TagEnd::Item) => {
                    open.pop();
                }
                _ => {}
            }
        }
        Ok(Self {
            bytes: bytes.to_vec(),
            items,
        })
    }

    /// The items in file order (a parent comes before its children).
    #[must_use]
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The file's own bytes, exactly as read.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The text of a span (spans always cut at character borders).
    #[must_use]
    pub fn text(&self, span: &Range<usize>) -> &str {
        std::str::from_utf8(&self.bytes[span.clone()]).unwrap_or_default()
    }

    /// The title of item `at`.
    #[must_use]
    pub fn title(&self, at: usize) -> &str {
        self.text(&self.items[at].title)
    }

    /// The end date of item `at`, when it has one.
    #[must_use]
    pub fn date(&self, at: usize) -> Option<&str> {
        self.items[at].date.as_ref().map(|d| self.text(d))
    }
}

fn describe(
    text: &str,
    marker: Range<usize>,
    done: bool,
    parent: Option<usize>,
    depth: usize,
) -> Item {
    let bytes = text.as_bytes();
    let line_end = bytes[marker.end..]
        .iter()
        .position(|b| *b == b'\n')
        .map_or(bytes.len(), |n| marker.end + n);
    let mut start = marker.end;
    while start < line_end && matches!(bytes[start], b' ' | b'\t') {
        start += 1;
    }
    let mut end = line_end;
    while end > start && matches!(bytes[end - 1], b' ' | b'\t' | b'\r') {
        end -= 1;
    }
    let mut date = None;
    if done && is_date(&bytes[start..end]) {
        date = Some(start..start + 10);
        start += 10;
        while start < end && matches!(bytes[start], b' ' | b'\t') {
            start += 1;
        }
    }
    Item {
        parent,
        depth,
        done,
        marker,
        date,
        title: start..end,
    }
}

/// `YYYY-MM-DD` at the start, followed by a blank or the end of the line (so a whole date is exactly ten bytes).
pub(crate) fn is_date(rest: &[u8]) -> bool {
    rest.len() >= 10
        && rest[..10].iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        })
        && (rest.len() == 10 || matches!(rest[10], b' ' | b'\t'))
}
