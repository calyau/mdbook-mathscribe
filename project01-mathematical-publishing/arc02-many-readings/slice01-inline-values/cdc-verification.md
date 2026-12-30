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

## Correction review · 4edf097 · accepted locally

Reviewed complete delta from d923294 to clean `4edf09749e70f8e7b5f3f5f52ff2ef635e6df` against current `cc-prompt-iteration01.md`. Only markdown.rs, scoped tests and guide02 changed. F1 is resolved by one parser LinkType policy: explicit inline/reference labels include text and soft/hard breaks; autolink/email and collapsed/shortcut target keys remain protected. Tight/loose list/quote labels follow the same live-request rejection while code/images/HTML/destinations remain literal. F2 is resolved by closed inline-code delimiters and a reader-facing rebuilt-page check. No accepted syntax or scope was reduced.

Independently reran fmt/check/test/strict Clippy with +1.95.0; all 29 tests pass (2 unit, 8 protocol, 19 scoped), including real host link/hostile text/source-edit tests. An initial direct helper invocation raced ahead of the asynchronous rebuild and exercised the prior d923 executable; it was not accepted as current-candidate evidence. After waiting and explicitly building current source, the separate production-subprocess matrix passed: ordinary and multiline explicit label output100, tight-list live label rejected with original position and empty stdout, autolink URL/implicit reference keys/tight code/destination source remained byte-identical. The actual supported-host tests prove external links still resolve correctly.

Installed current source via locked offline Cargo into a fresh owned root, then executed the corrected guide02 shell recipes against a copied source book with known 0.5.4 host. Only GUI open commands were replaced by DOM inspection. Both builds pass; decoded final spans are90,19,20,88.80 cents,22,23,F♯6,90, with fixed17 retaining98.95 cents. Guide/skill paths and corrected literal examples are coherent. Static DOM/XML evidence is not a visual-reader claim.

| Row | Final independent disposition |
|---|---|
| S1 | done: all typed core values and eight-value/irregular/raw/integer/text behavior freshly tested through production and real HTML |
| S2 | done: current full grammar/variant/missing-match/successor/XML and atomic original-location tests |
| S3 | done: current production boundary test asserts2 base/2 replay/5 display/1 input capture with reverse-authored parameters, equal effective variants and disjoint IDs; code inspection confirms one Runtime shared across recursive book processing |
| S4 | done: corrected link-type/container matrix and fresh real HTML links plus retained literals/CRLF/Unicode/metadata tests |
| S5 | done: current unrounded98.953 precision and default/narrow/reversed/real source-edit tests; shared base/replay/source/input identities verified |
| S6 | done: installed guide edit replay, current reader text/skill links and full retained host/Rust gates |

All six rows, both issued prompts and initial CC/CDC results remain preserved. No durable supporting artifacts beyond canonical records and intended source/docs/tests; disposable builds/installs are uncommitted. The initial and corrected source pins are distinct. No blocking finding remains. This is independent slice acceptance, not the final arc gate. No structural arc-plan amendment is required; record the explicit/implicit link context clarification and carry the working runtime into views. CLI/full exercise/companion/EPUB claims are not inferred.
