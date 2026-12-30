# Arc 01 · One equation in a real book

**v1.5 · Closed locally · 30 December 2026**

Deliver the project roadmap’s Rust preprocessor, a documented `book.toml` entry and nested HTML specimen, first for generated data and then for embedded/file-backed C2. Equations use Mathscribe’s native MathML. Definitions disappear while unrelated bytes and chapter metadata remain intact. Physical directories govern visibility independently of narrative order.

## Authorized execution

See the project’s Arc 01 execution authorization for roles/settings, branches and boundaries. Source mutation belongs to CC during assignments; planning to CDC, except CC’s explicitly assigned closing report. CDC independently reviews each slice; a fresh approved CDC context gates arc composition. No remote action or Arc 02. Required skills are collaboration-framework, project-management and rust-guidelines, with the prompt-authoring contract and targeted software-design guidance.

## Slices

| Slice | Useful increment | Dependency |
|---|---|---|
| 01 · `slice01-generated-equation` | Registry-backed Rust binary, actual mdBook JSON protocol, scoped external generated calculation, nested README HTML equation, literal controls, first guide and skill | clean main and cached pinned dependencies |
| 02 · `slice02-scoped-definitions` | Unified embedded/external two-pass definitions, forward references, disjoint IDs and rejected collisions, bounded contained C2 resolver, extraction guide | independently accepted Slice 01 |
| 03 · `slice03-host-version-diagnostic` · added remediation | Clear actual unsupported-host rejection before version-specific Book decoding | initial fresh A5 finding at fcf5fa4; Operator-relay approval |

The original two delivery slices retain implementation/review headroom; the fresh composition finding adds one narrowly scoped remediation slice below. Each has a separate local source commit on the dedicated branch; no integration or release claim follows.

## Fresh-gate remediation

The original two-slice delivery is preserved above. **Added Slice 03 · `slice03-host-version-diagnostic`:** reject a true unsupported host version before deserializing its version-specific Book shape, retaining all 0.5.4 behavior. Fresh review of fcf5fa4 confirmed A5 remains open: actual mdBook 0.4.52 fails with missing `items` before the explicit version check. Root/operator relay approved a corrective version-specific message and independent checks with both actual hosts and the true 0.4 shape. This fixes an original Arc 01 promise; it does not authorize 0.4 support or future-arc scope. Source remains frozen until the initial reviewer releases ownership, then CC owns this correction. The final slice count is now three, including remediation.

## Binding opening details

- Host protocol is mdBook 0.5.4 only; advertise HTML only. Unsupported renderer probes fail; unsupported actual invocations fail with no transformed book. Reject incompatible 0.4 context clearly. EPUB support remains Arc 03.
- Discover direct `*.toml` children of a `maths/` directory at each source hierarchy level, assigning them to its parent scope. `[preprocessor.mathscribe].directory` may override with one safe normal directory component; it does not alter scope semantics. Never derive IDs from filenames or parse unrelated TOML.
- Collect the whole book before resolving; load definitions in deterministic path/span order and reject every same-ID ancestor-chain or equal-scope pair, even unused. Allow disjoint branches. Embedded definitions come only from actual book content, including later chapters.
- Active Arc 01 fences are `mathscribe,define` and `mathscribe,equation`; other agreed operations and `#ms` remain Arc 02. Equation body is strict TOML with only nonempty string `calculation` and `expression`. Recognized unsupported operations produce a useful error, not a silently rendered code block.
- All logical document/data identities are source-relative, while canonical physical paths enforce containment. Definition data resolves from the definition’s physical source directory; external `maths/x.toml` may safely use `../data/x.json`. Use configured source root by default. No network or absolute author data references. Bounded regular-file reads: TOML 65,536 bytes, JSON 1 MiB.
- Slice 02 implements optional `data-root`, a book-root-relative configured directory for private inputs. It mirrors the source-relative definition directory: data paths still resolve relative to the defining file’s logical location, inside this independent canonical root. This keeps one definition visibility rule. Document the layout and inspect HTML outputs for non-copying of private inputs.
- CommonMark fence boundaries are authoritative. Leave code spans, indented listings, HTML comments and longer outer fences literal. Replace original byte ranges, not a reserialized Markdown AST; preserve CRLF, Unicode and unrelated code bytes. Handle nested list/quote contexts responsibly or reject active unsupported container placements with a precise diagnostic instead of corrupting them.
- Diagnostics show renderer, book-relative request chapter/line/column, definition location and actionable cause. Preserve known versus unavailable coordinates; never invent token spans. Avoid unrelated payload and absolute path disclosure. stdout is exactly one Book on success and empty on failure.

## Current execution

All three slices are independently closed: original delivery commits f70d3c4 and fcf5fa4, followed by focused remediation a8ba138. The original fresh gate remained open for the actual 0.4 host diagnostic; that evidence is preserved. The same fresh independent context accepted the corrected composition at `a8ba1382c10ef15a3e21494a81eea3324388e67e`. All 15 child rows and all seven amended arc rows are done, with all three slice retrospectives and the arc retrospective complete. Source is clean on the dedicated local branch; planning and source changes are committed locally. Main integration, further remote actions and release remain Duncan's decisions. Arc 02 is not opened or authorized.

## Composition and exit

Run actual subprocess checks and a fresh external consuming book with the known 0.5.4 host. Demonstrate generated and C2 equations, extraction/promotion with unchanged references, reversed chapters, disjoint IDs and failing collisions/escapes beside successes. Inspect rendered MathML and literal listing, metadata, stderr/exit status and dependency origin. Follow the shipped skill and guides. Arc ledger rows must all receive independently reproduced evidence. Retain broader project obligations open.

## Version History

- v1.0 · 2026-12-30 · Opened under Duncan’s Arc 01 authorization; selected documented discovery/configuration details and two usable increments without changing the v1.2 roadmap.

- v1.1 · 2026-12-30 · Slice 01 independently closed and Slice 02 opened; retained original two-slice scope after bubble-up review.

- v1.2 · 2026-12-30 · Slice 02 independently closed; assembled full composition and retrospectives for the fresh gate without changing the original scope.

## Independent composition assignment · issued 30 December 2026

Assigned reviewer: fresh OpenAI gpt-6.1-sol high context, separate from CDC assembler and CC author. Review source `fcf5fa49e72ca7f880e8e415817323c5cd2c56cd` from clean `feature/first-equation` in `.worktrees/arc01`, planning current gate packet. Read planning-root AGENTS, project plan/ledger, applicable design sections (opening checks, visibility, definition/equation fences, errors and implementation boundaries), this whole arc plan/ledger/closing report/retrospective and both child ledgers/verification/retrospective records. Inspect all source implementation, tests, manifest/lock dependency origins, user guides/skill and example; JSON fixture coverage is whole-file identity/ingestion plus schema projection rather than prose reading.

Load collaboration-framework, project-management and code-review entrypoints plus applicable independent-composition/Autonomous contracts and Rust guidance. Keep source review change-focused and apply the original Arc 01 scope; later inline operations, caches, CLI, EPUB, release packaging and sibling composition are not acceptance requirements here. Do not implement repairs, change source/index, mutate ledgers or manufacture a CRC role. You own only arc `cdc-verification.md`; CDC retains planning/index ownership and will reconcile your judgment. Report material findings before changing acceptance; source stays frozen until verdict.

Independently run Rust fmt/check/test/strict Clippy with Rust +1.95.0 and offline locked registry dependencies. The real-host test accepts MDBOOK_054; known 0.5.4 executable is `/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook` (default PATH mdbook is 0.4.52). Use a fresh external consuming book with actual current plugin binary/installed source: generated and C2 MathML structure/operands, original listing, visible definition-page prose, extraction/promotion with unchanged references, forward/reversed order, collision and disjoint ID controls, containment/private input and atomic failure behavior. At least one fresh assembled real-host demonstration is mandatory; child records alone do not close A3–A5. Follow actual guide/skill paths rather than copied summaries. Inspect complete reader HTML/MathML at relevant nodes; no EPUB/visual-reader claim is needed now.

Write arc `cdc-verification.md` identifying actual reviewer context/model setting, exact source/planning state, scope read, commands/results, A1–A6 row walk, direct versus retained evidence, findings, honest bubble-up verdict and remaining boundaries. Mark overall accepted only if the current Arc 01 capability composes. If material issues remain, keep gate open and return actionable source-grounded findings to CDC; no self-repair or scope reduction. No push, merge, publication, main edit or Arc 02. Repo/build writes require require_escalated; temporary scratch roots under /tmp are available. Independent tests may write only their owned disposable build/temp roots. Return a concise verdict and record path.

- v1.3 · 2026-12-30 · Fresh composition A5 finding at fcf5fa4 added Slice 03 after root/operator relay approval. Real 0.4-shaped input had bypassed the intended version diagnostic; original two deliveries and all historical reviews are preserved.


## Version History continuation

- v1.4 · 2026-12-30 · Slice 03 independently closed at a8ba138; all three child retrospectives complete, initial failed gate preserved and same fresh reviewer assigned an affected composition recheck.

## Independent composition correction assignment · issued 30 December 2026

Same fresh approved reviewer `/root/cdc/composition`, OpenAI gpt-6.1-sol high. Current source is clean `a8ba1382c10ef15a3e21494a81eea3324388e67e` on feature/first-equation, .worktrees/arc01. Preserve your full initial fcf5fa4 failed review and F1 evidence; append a clearly labelled correction-review section and update the current top verdict only after you determine it. Do not erase or relabel earlier runs as fresh.

Read the complete two-file delta from fcf5fa4 (src/main.rs and tests/protocol.rs), all Slice 03 open/close/verification/retrospective records, amended arc plan/ledger and current closing report/arc retrospective. Keep previously loaded scope/skills in force. Judge retained unaffected scanner/index/resolver/guide/XML evidence with explicit applicability reasons; input selection changed, so rerun full tests and actual supported-host composition. Rebuild/reinstall the current plugin into your owned scratch roots, test genuine actual 0.4.52 plus a true sections payload for the required/received message with nonzero/empty stdout, malformed supported payloads, and actual 0.5.4 generated+C2 HTML with relevant XML operands/literal/reader prose. Unchanged host tools need no reinstall. Required Rust fmt/check/test/strict Clippy remains. Inspect both actual source and effects; no repair or scope change.

Write only arc cdc-verification.md, identifying new source/planning state, actual author and current A1–A7 dispositions including the added remediation child. Confirm F1 resolved or keep it open with evidence. Child closures/retrospectives and final bubble-up must reconcile all three slices. Retain the original reviews' source/time and distinguish fresh checks from applicable retained evidence. All prior authority and no remote/main/Arc 02 boundaries remain; CDC owns index/ledgers/source mutation and will commit your released report. Return concise verdict and report path, then release report ownership.


## Closure follow-through

- v1.5 · 2026-12-30 · Fresh correction review accepted a8ba138 and resolved F1. Reconciled all three slices, 15 child rows and A1–A7; completed project bubble-up without opening Arc 02. Initial failed and successful independent evidence remains preserved.
