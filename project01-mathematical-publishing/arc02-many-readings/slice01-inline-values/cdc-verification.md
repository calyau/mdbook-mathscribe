# Slice 01 · CDC verification

**Initial review · d923294 · open for focused correction · 30 December 2026**

Reviewer `/root/cdc`, approved gpt-6.1-sol high; CC `/root/cdc/cc_arc02_01`, approved gpt-6-luna high. Reviewed clean source d92329403f946d8d1111193e7aa6aa20286665a1 against a8ba138 and issued cc-prompt.md. No source repair authored by reviewer. All six rows accounted for; current verdict is open, not independent acceptance.

Independently ran +1.95.0 fmt --check, check --offline --locked, test --offline --locked and strict Clippy --all-targets. All 27 tests pass (2 unit, 8 protocol, 17 scoped). Source inspection confirms actual scoped-key base/replay/display caches, sorted name/f64-bit identities including reverse-authored parameters, real file/evaluate/replay counters, typed Publication resolution and one-pass output splicing from stored original plans. All changed source/tests/docs/manifest and new guide were inspected; large output was recovered in bounded reads. Tests reproduce the eight values, precision/variant/source edit, irregular successor, hostile actual HTML text and existing root/protocol boundaries.

## Findings

**F1 · S4, blocking: link-context eligibility is inconsistent.** Separate production-binary specimens at d923294 confirm: ordinary multiline prose directive succeeds, but the same newline in an explicit link label reports missing closing braces; a tight-list explicit link label silently passes unchanged instead of the declared live-container error; an autolink URL `<https://example.org/{{#ms}}>` is treated as a live request instead of a literal destination. Collapsed and shortcut reference labels containing a directive are transformed even though that text is also the reference key, breaking target preservation. The scanner currently marks only Text label ranges and has a separate tight-list guard which excludes all links. These are one shared eligibility-policy issue. Existing tight-list code spans and link destinations correctly remain literal and must survive correction.

**F2 · S6, correction required: guide inline-code delimiters.** In docs/guides/02-writing-a-chapter.md, the named comparison and fixed-reference prose examples open a backtick before `{{#ms...}}` without closing it after the directive. They do not render as the intended two copyable inline examples. The edit recipe also prints entity-encoded span source while claiming to check reader values; prefer reopening/inspecting the rebuilt page or an explicitly decoded check without inventing a new author prerequisite.

## Row accounting and evidence retention

S1/S2/S3/S5 have independently reproduced arithmetic/grammar/cache/source-edit evidence at d923294; no result is promoted over a changed candidate yet. S4 remains open for F1 and S6 for F2 plus final guide replay. Initial successful and failing observations remain here. The focused correction may retain unchanged request/runtime/index/resolver evidence with an explicit delta-applicability judgment, but affected scanner/HTML/guide checks and required gates must run again. The implementation prompt/counters had caught reverse-order binding and bounds issues during self-review; their final code is correct in this candidate.

No scope/arc-plan change is required. Keep the same slice and bounded iteration, preserve initial prompt and CC report, and return for independent correction review. No durable supporting artifact is needed; concrete specimens are in the preserved iteration prompt and actual production route above.
