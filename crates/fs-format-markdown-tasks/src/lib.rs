//! The format package for a Markdown task list: GFM task items (`- [ ] title`, `- [x] 2026-12-23 title`), nested by indentation.
//!
//! Pattern: Adapter behind the one `Format` trait ([`TaskListFormat`]) over a Memento-like source map ([`TaskFile`]): the file's
//! own bytes are kept and every item knows its byte spans, so what this package did not change is written back byte for byte
//! (T9 of the Tasks cut). The file is a binding, never the truth: a reading only PROPOSES things to make (`create`, `child`,
//! `end`), the sync module diffs it against the stored tasks and a person accepts each change.

mod edit;
mod format;
mod parse;
mod spec;

pub use edit::{Edit, EditRefused};
pub use format::{TaskListFormat, WORD_CHILD, WORD_CREATE, WORD_END};
pub use parse::{Item, MAX_DEPTH, TaskFile, Unreadable};
pub use spec::{SHAPE, TEXT_MEDIA_TYPE, spec};
