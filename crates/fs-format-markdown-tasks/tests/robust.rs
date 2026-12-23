//! The source map holds for input nobody wrote by hand: any bytes read without a panic, a UTF-8 file comes back byte for byte,
//! and an edit changes nothing outside the box and the date.
//!
//! Pattern: Property test without a framework – a small fixed generator (a linear congruential sequence with a fixed seed), so a
//! failure repeats on every machine; the inputs are built from the pieces a task list is made of.

use fs_format_markdown_tasks::{Edit, EditRefused, TaskFile};

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next()).unwrap_or(0) % n
    }
}

const PIECES: &[&str] = &[
    "- [ ] ",
    "- [x] ",
    "  - [ ] ",
    "    - [x] 2026-12-23 ",
    "* [ ] ",
    "1. [ ] ",
    "- ",
    "> - [ ] ",
    "```\n",
    "~~~\n",
    "# Head\n",
    "title",
    "Überprüfung",
    "終わり",
    "\n",
    "\n\n",
    "\r\n",
    "\t",
    " ",
    "[ ]",
    "[x]",
    "2026-12-23 ",
    "<!-- - [ ] x -->",
    "|a|b|\n|-|-|\n",
];

fn generated(rng: &mut Lcg) -> String {
    (0..rng.below(40))
        .map(|_| PIECES[rng.below(PIECES.len())])
        .collect()
}

#[test]
fn generated_files_come_back_byte_for_byte_and_the_items_stay_inside_the_file() {
    let mut rng = Lcg(7);
    for _ in 0..2000 {
        let text = generated(&mut rng);
        let file = TaskFile::parse(text.as_bytes()).unwrap();
        assert_eq!(file.rewritten(&[]).unwrap(), text.as_bytes(), "{text:?}");
        for (at, item) in file.items().iter().enumerate() {
            assert!(
                item.marker.end <= item.title.start && item.title.end <= text.len(),
                "{text:?} item {at}"
            );
            assert!(
                text.is_char_boundary(item.title.start) && text.is_char_boundary(item.title.end),
                "{text:?}"
            );
            assert!(
                item.parent.is_none_or(|p| p < at),
                "a parent comes before its child: {text:?}"
            );
            assert!(
                !file.title(at).contains('\n'),
                "a title is one line: {text:?}"
            );
        }
    }
}

#[test]
fn a_tick_or_untick_changes_only_the_box_and_the_date() {
    let mut rng = Lcg(11);
    for _ in 0..2000 {
        let text = generated(&mut rng);
        let file = TaskFile::parse(text.as_bytes()).unwrap();
        let Some(at) = (!file.items().is_empty()).then(|| rng.below(file.items().len())) else {
            continue;
        };
        let item = &file.items()[at];
        let edit = if rng.below(2) == 0 {
            Edit::Tick {
                item: at,
                date: Some("2027-01-02".into()),
            }
        } else {
            Edit::Untick { item: at }
        };
        if item.title.is_empty() {
            assert_eq!(
                file.rewritten(&[edit]),
                Err(EditRefused::EmptyTitle(at)),
                "{text:?}"
            );
            continue;
        }
        let out = file.rewritten(&[edit]).unwrap();
        // everything before the box and everything after the title stays
        assert!(
            out.starts_with(&text.as_bytes()[..item.marker.start]),
            "{text:?}"
        );
        assert!(
            out.ends_with(&text.as_bytes()[item.title.start..]),
            "{text:?}"
        );
        let again = TaskFile::parse(&out).unwrap();
        assert_eq!(
            again.items().len(),
            file.items().len(),
            "an edit adds or removes no task: {text:?}"
        );
        assert_eq!(
            again.title(at),
            file.title(at),
            "the title is untouched: {text:?}"
        );
    }
}

#[test]
fn any_bytes_are_read_without_a_panic() {
    let mut rng = Lcg(13);
    for _ in 0..2000 {
        let bytes: Vec<u8> = (0..rng.below(200))
            .map(|_| u8::try_from(rng.below(256)).unwrap_or(0))
            .collect();
        if let Ok(file) = TaskFile::parse(&bytes) {
            assert_eq!(file.bytes(), &bytes[..]);
        }
    }
}
