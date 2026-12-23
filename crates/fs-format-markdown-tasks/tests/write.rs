//! The writing side: what is written reads back as the same tree, and a title or a date that would add lines or read back as
//! something else is refused before a byte is written (Advisor4 M2).
//!
//! Pattern: Contract test – table rows of trees in, text or a refusal out.

use fs_format_markdown_tasks::{MAX_DEPTH, SHAPE, TaskFile, TaskListFormat};
use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{Format, FormatProblem, Node};

fn tree(title: &str, done: bool, date: Option<&str>) -> Node {
    let mut root = Node::new(SHAPE, "");
    let mut task = Node::new("task", "1");
    task.values.push(Value::new("title", title));
    if done {
        task.values.push(Value::new("done", "true"));
    }
    if let Some(date) = date {
        task.values.push(Value::new("date", date));
    }
    root.children.push(task);
    root
}

#[test]
fn a_title_or_a_date_that_would_add_lines_is_refused_on_writing() {
    let format = TaskListFormat::default();
    for (title, date) in [
        ("x\n- [x] y", None),
        ("x\r- [ ] y", None),
        ("a\u{0085}b", None),
        ("a\0b", None),
        ("x", Some("2026-12-23\n- [x] y")),
        ("x", Some("2026-12-2")),
        ("x", Some("later")),
        ("", None),
        (" padded", None),
        ("padded ", None),
        ("2026-12-23 looks like a date", None),
    ] {
        let mut out = Vec::new();
        let got = format.write(&tree(title, true, date), &mut out);
        assert!(
            matches!(got, Err(FormatProblem::Broken(_))),
            "{title:?} {date:?}: {got:?}"
        );
        assert!(
            out.is_empty(),
            "nothing is written before the refusal is known"
        );
    }
}

#[test]
fn what_is_written_reads_back_as_the_same_tree() {
    let format = TaskListFormat::default();
    for (title, done, date) in [
        ("plain", false, None),
        ("with - [x] inside and * stars", false, None),
        ("done", true, Some("2026-12-23")),
        ("done, no date", true, None),
        ("Überprüfung ✓ 終わり", true, Some("2026-01-02")),
    ] {
        let mut out = Vec::new();
        format.write(&tree(title, done, date), &mut out).unwrap();
        let file = TaskFile::parse(&out).unwrap();
        assert_eq!(file.items().len(), 1, "{title}: one task, not more");
        assert_eq!(file.title(0), title);
        assert_eq!(file.items()[0].done, done);
        assert_eq!(file.date(0), if done { date } else { None });
    }
}

#[test]
fn a_tree_nested_beyond_the_bound_is_refused() {
    let mut node = tree("leaf", false, None);
    for _ in 0..=MAX_DEPTH {
        let mut parent = Node::new(SHAPE, "");
        let mut task = Node::new("task", "p");
        task.values.push(Value::new("title", "p"));
        task.children = std::mem::take(&mut node.children);
        parent.children.push(task);
        node = parent;
    }
    let got = TaskListFormat::default().write(&node, &mut Vec::new());
    assert!(matches!(got, Err(FormatProblem::Broken(_))), "{got:?}");
}
