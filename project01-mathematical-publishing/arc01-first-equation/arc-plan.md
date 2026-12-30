# Arc 01 · One equation in a real book

**v1.1 · Slice 02 active · 30 December 2026**

Deliver the project roadmap’s Rust preprocessor, a documented `book.toml` entry and nested HTML specimen, first for generated data and then for embedded/file-backed C2. Equations use Mathscribe’s native MathML. Definitions disappear while unrelated bytes and chapter metadata remain intact. Physical directories govern visibility independently of narrative order.

## Authorized execution

See the project’s Arc 01 execution authorization for roles/settings, branches and boundaries. Source mutation belongs to CC during assignments; planning to CDC, except CC’s explicitly assigned closing report. CDC independently reviews each slice; a fresh approved CDC context gates arc composition. No remote action or Arc 02. Required skills are collaboration-framework, project-management and rust-guidelines, with the prompt-authoring contract and targeted software-design guidance.

## Slices

| Slice | Useful increment | Dependency |
|---|---|---|
| 01 · `slice01-generated-equation` | Registry-backed Rust binary, actual mdBook JSON protocol, scoped external generated calculation, nested README HTML equation, literal controls, first guide and skill | clean main and cached pinned dependencies |
| 02 · `slice02-scoped-definitions` | Unified embedded/external two-pass definitions, forward references, disjoint IDs and rejected collisions, bounded contained C2 resolver, extraction guide | independently accepted Slice 01 |

Two cohesive slices retain implementation/review headroom. Each has a separate local source commit on the dedicated branch; no integration or release claim follows.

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

Slice 01 is independently closed at source `f70d3c4`; its retrospective preserves an intake-order lapse and a targeted pre-edit follow-through for Slice 02. No decomposition or scope change. Slice 02 now owns the remaining embedded/C2 increment. Source/index ownership returns to CC at its next dispatch.

## Composition and exit

Run actual subprocess checks and a fresh external consuming book with the known 0.5.4 host. Demonstrate generated and C2 equations, extraction/promotion with unchanged references, reversed chapters, disjoint IDs and failing collisions/escapes beside successes. Inspect rendered MathML and literal listing, metadata, stderr/exit status and dependency origin. Follow the shipped skill and guides. Arc ledger rows must all receive independently reproduced evidence. Retain broader project obligations open.

## Version History

- v1.0 · 2026-12-30 · Opened under Duncan’s Arc 01 authorization; selected documented discovery/configuration details and two usable increments without changing the v1.2 roadmap.

- v1.1 · 2026-12-30 · Slice 01 independently closed and Slice 02 opened; retained original two-slice scope after bubble-up review.
