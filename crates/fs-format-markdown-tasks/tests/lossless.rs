//! The source map is lossless: a file that is read and written without an edit comes back byte for byte, and an edit changes only
//! the bytes of the box and the date.
//!
//! Pattern: Contract test – table of files in, the same bytes out; every row is one habit of a real checklist file.

use fs_format_markdown_tasks::{Edit, EditRefused, TaskFile};

const FILES: &[(&str, &str)] = &[
    ("plain", "- [ ] one\n- [x] two\n"),
    ("no final newline", "- [ ] one\n- [x] 2026-12-23 two"),
    ("crlf", "- [ ] one\r\n  - [x] 2026-12-23 two\r\n"),
    (
        "prose around",
        "# Plan\n\nWords before.\n\n- [ ] a task\n\nWords after, *kept*.\n",
    ),
    ("star and plus markers", "* [ ] star\n+ [x] plus\n"),
    ("ordered", "1. [ ] first\n2. [x] second\n"),
    (
        "tabs and blanks",
        "-\t[ ]\ttab\n-   [x]   2026-12-23   wide  \n",
    ),
    (
        "code fence is no item",
        "```\n- [ ] not a task\n```\n- [ ] a task\n",
    ),
    (
        "plain bullet and task",
        "- a bullet\n- [ ] a task\n  - [ ] nested\n",
    ),
    ("empty", ""),
    ("only prose", "nothing to do here\n"),
    ("unicode", "- [ ] Überprüfung ✓\n- [x] 2026-12-23 終わり\n"),
    (
        "hard wrap",
        "- [ ] a long title\n  continues here\n- [ ] next\n",
    ),
];

#[test]
fn a_file_without_an_edit_comes_back_byte_for_byte() {
    for (name, text) in FILES {
        let file = TaskFile::parse(text.as_bytes()).unwrap();
        assert_eq!(file.bytes(), text.as_bytes(), "{name}: bytes kept");
        assert_eq!(file.rewritten(&[]).unwrap(), text.as_bytes(), "{name}");
    }
}

/// title, end date, ticked, parent, depth
type Row<'a> = (&'a str, Option<&'a str>, bool, Option<usize>, usize);

#[test]
fn the_items_are_found_with_title_date_and_nesting() {
    let file = TaskFile::parse(
        b"# Plan\n- [ ] one\n  - [x] 2026-12-23 two\n    - [ ] three  \n- [x] four\n```\n- [ ] no\n```\n",
    )
    .unwrap();
    let got: Vec<Row> = file
        .items()
        .iter()
        .enumerate()
        .map(|(at, i)| (file.title(at), file.date(at), i.done, i.parent, i.depth))
        .collect();
    assert_eq!(
        got,
        vec![
            ("one", None, false, None, 0),
            ("two", Some("2026-12-23"), true, Some(0), 1),
            ("three", None, false, Some(1), 2),
            ("four", None, true, None, 0),
        ]
    );
}

#[test]
fn a_tick_changes_only_the_box_and_the_date() {
    let text = "Intro\n\n- [ ] one\n  - [x] 2026-01-01 two\n- [ ] three\n";
    let file = TaskFile::parse(text.as_bytes()).unwrap();
    let out = file
        .rewritten(&[
            Edit::Tick {
                item: 0,
                date: Some("2026-12-23".into()),
            },
            Edit::Tick {
                item: 1,
                date: Some("2026-12-24".into()),
            },
        ])
        .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "Intro\n\n- [x] 2026-12-23 one\n  - [x] 2026-12-24 two\n- [ ] three\n"
    );
}

#[test]
fn an_untick_takes_the_date_with_it_and_a_tick_without_a_date_keeps_the_old_one() {
    let text = "- [x] 2026-01-01 one\n- [x] 2026-02-02 two\n";
    let file = TaskFile::parse(text.as_bytes()).unwrap();
    let out = file
        .rewritten(&[
            Edit::Untick { item: 0 },
            Edit::Tick {
                item: 1,
                date: None,
            },
        ])
        .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "- [ ] one\n- [x] 2026-02-02 two\n"
    );
}

#[test]
fn an_edit_that_names_no_item_or_names_one_twice_is_refused() {
    let file = TaskFile::parse(b"- [ ] one\n").unwrap();
    assert_eq!(
        file.rewritten(&[Edit::Untick { item: 3 }]),
        Err(EditRefused::NoItem(3))
    );
    assert_eq!(
        file.rewritten(&[
            Edit::Untick { item: 0 },
            Edit::Tick {
                item: 0,
                date: None
            }
        ]),
        Err(EditRefused::Twice(0))
    );
}

#[test]
fn a_date_that_is_not_exactly_a_date_is_refused_so_no_line_break_reaches_the_file() {
    let file = TaskFile::parse(b"- [ ] one\n").unwrap();
    for bad in [
        "2026-12-23\n- [x] more",
        "2026-12-23 ",
        " 2026-12-23",
        "2026-12-2",
        "26-12-2023",
        "",
        "2026-12-23x",
    ] {
        assert_eq!(
            file.rewritten(&[Edit::Tick {
                item: 0,
                date: Some(bad.into())
            }]),
            Err(EditRefused::BadDate(0)),
            "{bad:?}"
        );
    }
}

#[test]
fn bytes_that_are_no_text_and_items_nested_too_deep_are_refused() {
    use fs_format_markdown_tasks::{MAX_DEPTH, Unreadable};
    assert_eq!(
        TaskFile::parse(&[0xff, 0xfe, b'-']),
        Err(Unreadable::NotText)
    );
    let mut deep = String::new();
    for d in 0..=MAX_DEPTH {
        deep.push_str(&"  ".repeat(d));
        deep.push_str("- [ ] x\n");
    }
    assert_eq!(TaskFile::parse(deep.as_bytes()), Err(Unreadable::TooDeep));
}

#[test]
fn an_item_without_a_title_cannot_be_edited_because_the_edit_could_change_what_the_file_means() {
    // `1. [ ]` followed by an indented `- [x]`: ticking the empty first item makes the nested box a task (found by tests/robust.rs)
    let file = TaskFile::parse(b"1. [ ]\n\n    - [x]\n").unwrap();
    assert_eq!(
        file.rewritten(&[Edit::Tick {
            item: 0,
            date: None
        }]),
        Err(EditRefused::EmptyTitle(0))
    );
}
