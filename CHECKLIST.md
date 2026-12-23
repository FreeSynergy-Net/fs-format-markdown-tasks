# Checklist: fs-format-markdown-tasks

What is left to complete THIS repo (English; public).

- [ ] 23.12. The words `create` / `child` / `end` are neutral: the sync module (`fs-module-sync`, TV-5) maps them to the commands of the task module (`create`, `task.end` with outcome and time); this package never names a module command.
- [ ] 23.12. Open: the shape is `task-list` (Advisor1) but the module that takes the tasks has the kind `Task`; the kit asks for `<shape>.<word>` commands (the test declares them on a kind `TaskList`). Decide with the task module how shape and kind meet (a kind `task-list`, or the host maps the shape to `Task`).
- [ ] 23.12. The ONE writeback rule for Markdown (idea 4 "spelling may change" vs T9 "source map"): this slice writes back only ticks and unticks into the file's own bytes; a title edit in the store is not written back yet (decision with Advisor2, S2 of VIEW-advisor2-tasks-views-sync).
- [ ] 23.12. Hand edits of a file: the `ImportProposal` diff against the stored tasks and the binding's source map is the sync module's, not this package's (it needs the `Reading` of the new bytes beside the stored revision).
- [ ] 23.12. Titles that run over several lines: only the first line is the title, the rest stays prose of the file. Check with C11 whether a later line is a description.
- [ ] 23.12. The declaration has no field for "runs unsealed here" (Advisor3, section 5a A2): the README says it; add the field value when the declaration gets one.
- [ ] 23.12. Crate check (TV-0): `pulldown-cmark` 0.13 with task lists and offset spans is enough, `comrak` is not needed; confirm licence and MSRV with a short Haiku look.
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight.

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Capture program track (23.12.)
- [ ] WR-7: WR-7: Finish the fs-format-markdown-tasks package: GFM task lists, nesting, source map with line spans, lossless writeback, hand edits as import proposals.
- [ ] Decide: whether the task-list shape or kind Task is used, and settle the one Markdown writeback rule for WR-7.
- [ ] WR-7b: Add generated-input robustness tests to fs-format-markdown-tasks: byte-for-byte writeback, edit bounds, no panic on any input.

### Leftovers of 16.12. (wind-down)
- [ ] TC-5: TC-5: Add a Markdown task-list format with a source map (GFM, lossless: load then save gives the same bytes; hand edits become import proposals).
