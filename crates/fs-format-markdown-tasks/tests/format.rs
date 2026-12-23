//! The package as the object layer sees it: the rules every format keeps (`run_format`), what a reading proposes, the shape that
//! keeps it apart from the plain Markdown package, and the canonical writing.
//!
//! Pattern: Contract test – the kit of the released object layer plus the facts of this package.

use fs_format_markdown_tasks::{
    SHAPE, TEXT_MEDIA_TYPE, TaskListFormat, WORD_CHILD, WORD_CREATE, WORD_END,
};
use fs_kernel_formats::KindKey;
use fs_kernel_interfaces::module::{CommandFacts, Declaration, Value};
use fs_kernel_interfaces::object::{
    CheckedName as _, CommandKey, Format, FormatProblem, KindName, Node, ReadLimits, run_format,
};

const LIST: &str = "- [ ] one\n  - [x] 2026-12-23 two\n- [x] three\n";

// The kit asks for `<shape>.<word>`: the shape of this package is `task-list` (Advisor1), so the words are declared on a kind of that
// name. How the shape `task-list` meets the kind `Task` of the task module is an open card (CHECKLIST.md): the sync module maps.
fn declared() -> Declaration {
    let import = |word: &str| {
        CommandFacts::new(
            CommandKey::parse(&format!("task-list.{word}")).unwrap(),
            KindName::parse("TaskList").unwrap(),
            word,
        )
        .for_import()
    };
    Declaration::of(vec![
        import(WORD_CREATE),
        import(WORD_CHILD),
        import(WORD_END),
    ])
    .expect("a declaration")
}

fn kind() -> KindKey {
    KindKey::parse(SHAPE).unwrap()
}

fn text(values: &[Value], path: &str) -> Option<String> {
    values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.clone())
}

#[test]
fn the_rules_of_a_format_hold() {
    let report = run_format(
        &TaskListFormat::default(),
        LIST.as_bytes(),
        &[0xff, 0xfe, 0x00],
        &declared(),
    );
    assert!(report.failures().is_empty(), "{:?}", report.failures());
}

#[test]
fn the_declaration_says_task_list_so_a_document_is_never_offered_this_package() {
    let spec = TaskListFormat::default();
    let spec = spec.spec();
    assert_eq!(spec.media_type.as_str(), TEXT_MEDIA_TYPE);
    assert!(spec.shapes.iter().any(|s| s == &kind()));
    assert!(!spec.shapes.iter().any(|s| s.as_str() == "document"));
    let mut sink = Vec::new();
    let document = Node::new("document", "");
    assert_eq!(
        TaskListFormat::default()
            .write(&document, &mut sink)
            .unwrap_err(),
        FormatProblem::NotOffered
    );
    assert_eq!(
        TaskListFormat::default()
            .read(
                &mut LIST.as_bytes(),
                &KindKey::parse("document").unwrap(),
                ReadLimits::new(1 << 20, 10)
            )
            .unwrap_err(),
        FormatProblem::NotOffered
    );
}

#[test]
fn a_reading_proposes_tasks_children_and_ends_in_file_order() {
    let reading = TaskListFormat::default()
        .read(&mut LIST.as_bytes(), &kind(), ReadLimits::new(1 << 20, 10))
        .unwrap();
    let words: Vec<(&str, u32, Option<u32>)> = reading
        .made
        .iter()
        .map(|m| (m.word.as_str(), m.place, m.onto))
        .collect();
    assert_eq!(
        words,
        vec![
            ("create", 0, None),
            ("child", 1, Some(0)),
            ("end", 2, Some(1)),
            ("create", 3, None),
            ("end", 4, Some(3)),
        ]
    );
    assert_eq!(
        text(&reading.made[1].values, "title").as_deref(),
        Some("two")
    );
    assert_eq!(
        text(&reading.made[2].values, "outcome").as_deref(),
        Some("done")
    );
    assert_eq!(
        text(&reading.made[2].values, "time").as_deref(),
        Some("2026-12-23")
    );
    assert_eq!(
        text(&reading.made[4].values, "time"),
        None,
        "a ticked box without a date has no time"
    );
    assert!(
        reading
            .checked(&kind(), &declared(), ReadLimits::new(1 << 20, 10))
            .is_ok(),
        "the reading keeps every rule of a reading"
    );
}

#[test]
fn a_reading_stops_at_the_bounds() {
    let format = TaskListFormat::default();
    assert_eq!(
        format
            .read(&mut LIST.as_bytes(), &kind(), ReadLimits::new(4, 10))
            .unwrap_err(),
        FormatProblem::TooLarge
    );
    assert_eq!(
        format
            .read(&mut LIST.as_bytes(), &kind(), ReadLimits::new(1 << 20, 3))
            .unwrap_err(),
        FormatProblem::TooLarge
    );
    assert_eq!(
        format
            .read(
                &mut &[0xffu8, 0xfe][..],
                &kind(),
                ReadLimits::new(1 << 20, 10)
            )
            .unwrap_err(),
        FormatProblem::NotThisFormat
    );
}

#[test]
fn a_tree_is_written_as_a_canonical_list_and_reads_back_the_same() {
    let mut root = Node::new(SHAPE, "");
    let mut one = Node::new("task", "1");
    one.values.push(Value::new("title", "one"));
    let mut two = Node::new("task", "2");
    two.values.push(Value::new("title", "two"));
    two.values.push(Value::new("done", "true"));
    two.values.push(Value::new("date", "2026-12-23"));
    one.children.push(two);
    root.children.push(one);
    let mut out = Vec::new();
    TaskListFormat::default().write(&root, &mut out).unwrap();
    assert_eq!(
        String::from_utf8(out.clone()).unwrap(),
        "- [ ] one\n  - [x] 2026-12-23 two\n"
    );
    let reading = TaskListFormat::default()
        .read(&mut &out[..], &kind(), ReadLimits::new(1 << 20, 10))
        .unwrap();
    assert_eq!(reading.made.len(), 3);
}
