//! The package as the object layer sees it: the `Format` trait over the source map.
//!
//! Pattern: Adapter – bytes to a PROPOSAL (`Reading`) and a tree to canonical bytes. The words are neutral: `create` (a task),
//! `child` (a task made under a task of this reading) and `end` (a ticked box: the outcome `done` and its time). The sync module
//! maps them to the commands of the task module; this package never names a module command.

use std::io::{Read, Write};

use fs_kernel_formats::{FormatSpec, KindKey};
use fs_kernel_interfaces::object::{
    Format, FormatProblem, Keyed, LeftOut, Made, Node, ReadLimits, Reading, Written,
};

use crate::edit::whole_date;
use crate::parse::is_date;
use crate::parse::{MAX_DEPTH, TaskFile, Unreadable};
use crate::spec::{SHAPE, spec};

/// A new task of its own.
pub const WORD_CREATE: &str = "create";
/// A task under a task this reading made (a nested item).
pub const WORD_CHILD: &str = "child";
/// The end of a task this reading made (a ticked box): value `outcome` = `done`, value `time` = the date when the item has one.
pub const WORD_END: &str = "end";

/// The Markdown task list format package.
#[derive(Clone, Debug)]
pub struct TaskListFormat {
    spec: FormatSpec,
}

impl Default for TaskListFormat {
    fn default() -> Self {
        Self { spec: spec() }
    }
}

impl Keyed for TaskListFormat {
    fn key(&self) -> &str {
        self.spec.media_type.as_str()
    }
}

fn value_of<'a>(node: &'a Node, path: &str) -> Option<&'a str> {
    node.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
}

/// A title or a date goes into ONE line of the person's file: a line break or a control character would add tasks or text of
/// its own (and read back as something else), so it is refused.
fn one_line(text: &str) -> bool {
    !text.chars().any(char::is_control)
}

/// A title that reads back as the same title: not empty (`- [ ] ` alone is no task item), no blank at either end (the reading trims them), and for a ticked item no date
/// at its start (the reading would take it as the end date).
fn reads_back(title: &str, done: bool) -> bool {
    !title.is_empty() && title.trim() == title && !(done && is_date(title.as_bytes()))
}

fn write_items(nodes: &[Node], depth: usize, out: &mut String) -> Result<(), FormatProblem> {
    if depth >= MAX_DEPTH {
        return Err(FormatProblem::Broken("the tree nests too deep".to_owned()));
    }
    for node in nodes {
        let done = value_of(node, "done") == Some("true");
        let title = value_of(node, "title").unwrap_or_default();
        if !one_line(title) {
            return Err(FormatProblem::Broken(
                "a title holds a line break or a control character".to_owned(),
            ));
        }
        if !reads_back(title, done) {
            return Err(FormatProblem::Broken(
                "a title would read back as another title".to_owned(),
            ));
        }
        out.push_str(&"  ".repeat(depth));
        out.push_str(if done { "- [x] " } else { "- [ ] " });
        if let (true, Some(date)) = (done, value_of(node, "date")) {
            if !whole_date(date) {
                return Err(FormatProblem::Broken("a date is not YYYY-MM-DD".to_owned()));
            }
            out.push_str(date);
            out.push(' ');
        }
        out.push_str(title);
        out.push('\n');
        write_items(&node.children, depth + 1, out)?;
    }
    Ok(())
}

impl Format for TaskListFormat {
    fn spec(&self) -> &FormatSpec {
        &self.spec
    }

    fn read(
        &self,
        bytes: &mut dyn Read,
        into: &KindKey,
        limits: ReadLimits,
    ) -> Result<Reading, FormatProblem> {
        if !self.spec.shapes.contains(into) {
            return Err(FormatProblem::NotOffered);
        }
        let mut data = Vec::new();
        bytes
            .take(limits.bytes.saturating_add(1))
            .read_to_end(&mut data)
            .map_err(|e| FormatProblem::Io(e.to_string()))?;
        if u64::try_from(data.len()).unwrap_or(u64::MAX) > limits.bytes {
            return Err(FormatProblem::TooLarge);
        }
        let file = TaskFile::parse(&data).map_err(|why| match why {
            Unreadable::NotText => FormatProblem::NotThisFormat,
            Unreadable::TooDeep => FormatProblem::Broken("the items nest too deep".to_owned()),
        })?;
        let mut places: Vec<u32> = Vec::with_capacity(file.items().len());
        let mut next: u32 = 0;
        let mut reading = Reading::default();
        for (at, item) in file.items().iter().enumerate() {
            let made = reading.made.len() + 1 + usize::from(item.done);
            if made > limits.made {
                return Err(FormatProblem::TooLarge);
            }
            let place = next;
            next += 1;
            places.push(place);
            let task = match item.parent {
                None => Made::record(place),
                Some(parent) => Made::added(place, WORD_CHILD, places[parent]),
            };
            reading.made.push(task.with("title", file.title(at)));
            if item.done {
                let mut end = Made::added(next, WORD_END, place).with("outcome", "done");
                next += 1;
                if let Some(date) = file.date(at) {
                    end = end.with("time", date);
                }
                reading.made.push(end);
            }
        }
        reading.left_out.push(LeftOut::new(
            "everything that is no task item",
            "stays in the file; the file is a binding, only its task items are read",
        ));
        Ok(reading)
    }

    fn write(&self, tree: &Node, out: &mut dyn Write) -> Result<Written, FormatProblem> {
        if tree.kind != SHAPE {
            return Err(FormatProblem::NotOffered);
        }
        let mut text = String::new();
        write_items(&tree.children, 0, &mut text)?;
        out.write_all(text.as_bytes())
            .map_err(|e| FormatProblem::Io(e.to_string()))?;
        Ok(Written::default())
    }
}
