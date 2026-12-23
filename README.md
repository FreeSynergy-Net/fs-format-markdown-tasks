# fs-format-markdown-tasks

The format package for a Markdown task list of FreeSynergy: GFM task items (`- [ ] title`, `- [x] 2026-12-23 title`), nested by indentation. It implements the one `Format` trait of the object layer with the shape `task-list`.

**State: first slice (local).** Reading gives a *proposal* (`create`, `child`, `end`), never a command; the file stays a binding, not the truth. The file's own bytes are kept with a source map, so writing back without an edit returns the same bytes, and a tick changes only the box and the date.

The parser is `pulldown-cmark` (foreign code, used as it is). The package runs unsealed in the process of whoever calls it; the host says where it runs.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
