# Changelog

Version = tag.

## 0.0.1

- Working version, only lightly tested, may change. Written with AI help (Claude Sonnet 5.5).
- Changed (AI-written, Claude Sonnet 5.5, C15; behaviour): `rewritten` refuses an edit of an item without a title (`EditRefused::EmptyTitle`): a box with nothing after it is not reliably a task item, and ticking it could turn a nested box into a task (found by the generated-input rows of `tests/robust.rs`: 2000 files each for the byte-for-byte writeback, the edit bounds and the panic freedom).
- First slice (AI-written, Claude Sonnet 5.5, C15; card TC-5 / WR-7; Added): the format package for a Markdown task list. `TaskFile` keeps the bytes and the spans of every task item (box, end date, title, nesting by the nearest enclosing task item, at most 16 deep); `rewritten` applies `Edit::Tick` / `Edit::Untick` and copies every other byte as it was (no edit = the same bytes); `TaskListFormat` implements `Format` with the shape `task-list` (not `document`, so the plain Markdown package is never offered for a task import): `read` proposes `create` / `child` / `end` things (`end` carries `outcome` = `done` and the date as `time`), `write` makes a canonical list from a tree. `rewritten` refuses a date that is not exactly `YYYY-MM-DD`; `write` refuses a title or date with a line break or control character, a title that would read back as another (empty, blank at an end, a date at the start of a ticked title) and a tree nested beyond 16. Tests: `tests/lossless.rs`, `tests/format.rs` (the `run_format` kit), `tests/write.rs`.
