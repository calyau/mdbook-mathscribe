# mdbook-mathscribe · Project 01

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| P1 | First usable book | Build one equation in a nested HTML chapter. Check fallback diagnostics. | correctness-grade | Arc 01 | open |  |  |
| P2 | Shared computed meanings | Run the threshold edit. Inspect prose, substitution, table and literal code. | serious | Arc 02 | open |  |  |
| P3 | Edition fidelity | Render offline HTML and EPUB, inspect artefacts, reader output, alternative text and local references. | correctness-grade | Arc 03 | open |  |  |
| P4 | Downstream composition | Build from packaged plugin alone and with its sibling. Replay the chapter from the guide and reconcile values. | correctness-grade | Project goal | open |  |  |
| P5 | Independent acceptance | Walk each arc closure and outstanding finding. Record independent reproduction and Duncan’s decision. | correctness-grade | Project close | open |  |  |
| P6 | Protocol and literal preservation | Run the real subprocess and both renderer probes. Check JSON-only success, errors, draft and nested traversal, source versus output path, CRLF, Unicode, code spans, outer longer fences, adjacent directives and other preprocessors. Confirm unchanged source slices byte-for-byte. | correctness-grade | Arc 01 and Arc 02 | open |  |  |
| P7 | Host-controlled data and diagnostics | Exercise both fixture roots, safe parent references, missing and escaping files, symlinks, oversized inputs, malformed options, cycles, missing fields, duplicate coordinates and invalid arithmetic. Inspect actual context and output for accidental data exposure. | correctness-grade | Arc 01 and Arc 02 | open |  |  |
| P8 | Replay, identity and independence | Compare default, edited, replayed, permuted, whitespace-only and one-frequency changes. Check counter evidence for evaluation reuse per invocation across chapters, duplicate document IDs at two locations and changed display precision. | correctness-grade | Arc 02 | open |  |  |
| P9 | Ordered and generated domains | Reconcile all 33 raw observations, 32 intervals, ideal 1–128, irregular successors, both piano predicates and the 20–24 viewport with source 25. Match the independent interval oracle within 1e-9 cents. Use 98.953 to distinguish raw selection from display rounding. | correctness-grade | Arc 02 | open |  |  |
| P10 | Transfer and meaningful absence | Run the population example, verify derived lineage and actual elapsed days, and distinguish an empty selection, a requested missing result and an unknown name. Compile the companion’s scalar and tied-reduction examples separately. | serious | Arc 02 | open |  |  |
| P11 | Publication at the point of use | Compare LaTeX and actual MathML operands and domains, prose and table escaping, units, narrow and wide layouts, and the packaged EPUB manifest, spine, links, identifiers, validation and alternative in a named reader. Repeat after a parameter edit. | correctness-grade | Arc 03 | open |  |  |

## How to use this ledger

The original identifiers P1–P5 retain their v1.0 wording and strengths. P6–P11 expand the supporting checks. Walk P5 last after reconciling every arc and the full [exercise book](design.md#the-exercise-book). A rendering rehearsal with pre-expanded Markdown does not meet any plugin acceptance criterion.

P4 includes an independent installation and a separate paired build with the actual mdbook-plotters plugin in both orders. Until that sibling exists, record the standalone result separately and keep P4 open. A change to this dependency requires an explicit decision. See the [roadmap](project-plan.md) and [edition design](design.md#editions-and-adjacent-tools).
