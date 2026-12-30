# Slice 03 · CC proposed closing report

**Proposed complete · 30 December 2026.** Source ownership released for CDC
independent verification. This report records a proposal, pending acceptance.

## Assignment and source

- Assignment `arc02-many-readings/slice03-author-cli/cc-prompt.md`.
- Clean baseline `5344c48` on `feature/many-readings` in `.worktrees/arc02`.
- Local source commit `fce4e8c084377e2876ab995ebbd53bcfbd4e32e5`.
  Explicitly staged 15 assigned source files, checked the staged diff, and
  committed with both adjacent required co-author trailers. Source and index
  are clean. No remote, main, Arc 01, core, other-repository or Arc 03 action.

## Intake and readback

Before edits, I read the complete prompt, slice and arc plans and ledgers,
Slice 02 verification and retrospective, source modules, affected tests,
README, skill, guides and examples. I read the routed project authorization,
CLI/diagnostics, boundaries and rebuild sections. The skill intake covered
collaboration-framework, project-management, rust-guidelines,
engineering-methods and software-design entrypoints, project-management
Autonomous/Expedited routing, prompt-authoring intake, the requested Rust
error and anti-pattern sections, and the software-design identity and
boundary guides. Truncated output was recovered in bounded reads before
the receipt. CDC acknowledged the readback before editing.

Registry queries covered native summary parsing and types, driver loading,
builtin transforms, ordering and renderer selection, Config parsing and
environment APIs, context and chapter constructors, and the Mathscribe
published cell, operand, origin, selection and lineage getters. The readback
committed to shared runtime ownership, native source context, explicit
limitations, actual selected/fixed explanations and real-host escape parity.

## Proposed row walk

| Row | Proposed disposition and evidence |
| --- | --- |
| C1 | Proposed done. Four strict read-only commands share the prepared index and runtime with the preprocessor. Tests cover no-argument protocol isolation, strict arguments, help, stdout/stderr and exit behavior, atomic failures, unchanged book files and missing chapters. |
| C2 | Proposed done. Check evaluates unused definitions as well as actual uses through shared runtime paths. Tests cover unused success, bad unused arithmetic/data, and no-match display versus failing inline use. |
| C3 | Proposed done. List exposes embedded and external definitions with true scopes and origins. References uses the same transformed chapter snapshot and scope resolution as publication. Tests cover forward and private scopes, disjoint IDs and `--from`, actual uses and literal controls. Output ordering is stable and unknown names have actionable diagnostics. |
| C4 | Proposed done. Explain traces actual typed selections and values, including 17→18 at raw 98.95459223036794 and published 98.95. Fixed 17 remains fixed after 100→90, while the narrow variant selects 19. Raw text, integer, parameter, generated and nested derived lineage are exercised. |
| C5 | Proposed done. Native Config and SUMMARY parsing, actual index/links transforms and native ordering establish the supported HTML 0.5.4 context. Tests cover nested paths, BOM, environment overrides, renderer/default ordering, cycles, unsupported earlier preprocessors and IO helpers. No external preprocessor or arbitrary helper read is executed. Actual host builds distinguish two on-disk backslashes from one, with code/fence controls. Positions identify transformed input. Protocol token-level and native Config numeric typing remain distinct adapters to VariantConfig, with ancestor and leaf override controls. |
| C6 | Proposed done. Guide 04, README and skill link the author route. Fresh offline installation and all four guide shell blocks were replayed against the actual 0.5.4 host. The intentional broken reference failed and its correction rebuilt. Rendered tables, MathML, LaTeX and local links were inspected. All Rust and actual-host regression gates passed. |

## Verification and limits

- Rust 1.95: `cargo +1.95.0 fmt --all --check`,
  `check --offline --locked`, `test --offline --locked`, and
  `clippy --offline --locked --all-targets -- -D warnings` passed.
  Tests total 48, comprising 2 unit, 10 CLI, 8 protocol and 28 scoped tests.
- Real host `/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook`
  reports 0.5.4. Final fresh guide replay completed in
  `/private/tmp/mathscribe-s03-replay-6b3heM`. The guide created its own fresh
  plugin install root and retained the known host on PATH. Temporary outputs
  are disposable and are not committed.
- Source loading supports regular text files up to 4 MiB, safe chapter paths
  and canonical containment. SUMMARY is passed unchanged to the native
  parser, while exactly one leading chapter BOM is removed. Native
  join/strip-prefix preserves internal dot, doubled slash and parent segments;
  unsafe or unsupported paths are rejected by the existing path guard.
  Positions refer to transformed input, not exact original token columns.
- Earlier potentially running unknown preprocessors and IO-producing native
  links helpers are rejected. Later preprocessors are not executed. CLI
  supports the HTML 0.5.4 source context and makes no EPUB or package claim.
- `mdbook-driver` and `mdbook-summary` are pinned to 0.5.4 for actual native
  transforms and parsing. The pulldown-cmark pin moved from 0.13.2 to cached
  0.13.6 to unify the native summary dependency. The lockfile records the
  dependency closure. Native parsed Config projection avoids reparsing
  TOML with a different parser version.
- During development, test oracle expectations for required descriptions
  and transformed coordinates were corrected. Native environment numeric
  handling and baseline repair were fixed and covered by regression tests.
  Final gates and the fresh host replay ran after those changes.

## Source inventory and bubble-up

The commit changes Cargo manifests/lock, README, guide 04, the skill,
`src/{cli,host,index,main,markdown,prepared,request,runtime,views}.rs` and
`tests/cli.rs`. Shared preparation owns index/runtime planning, host loading
owns safe native context, and CLI owns presentation and typed lineage.
No durable supplemental artifact was created. CDC should independently
reproduce the gates, host parity controls and guide before accepting C1–C6.
No next slice has been started.

## Correction 01 · Proposed complete

Assignment `cc-prompt-iteration01.md`, from clean
`fce4e8c084377e2876ab995ebbd53bcfbd4e32e5`. The prompt, current ledger,
slice plan and CLI lookup paths were read before the acknowledged readback.
Local commit `fcf4a64e31d6cbe0b5cddb764e4b8d05d9e25b0b` changes only
`src/cli.rs` and `tests/cli.rs`, with both required co-author trailers.
Source and build ownership released cleanly.

Per-use lookup failures now include operation and book-relative transformed
input position. The `--from` lookup failure identifies the supplied chapter
without inventing a token position. The regression checks a valid scoped
inventory, the actual out-of-scope use at `src/outside.md:3:1`, both failing
reference routes, existing explain context, empty stdout and unchanged files.

The focused regression and full 49 tests passed, along with Rust 1.95
format, check and clippy with warnings denied. A fresh offline install and
real mdBook 0.5.4 build and diagnostic controls passed in disposable
`/private/tmp/mathscribe-correction01-ErClds`. The host reports
`outside.md:3:1` and the CLI reports `src/outside.md:3:1`.
An initial assertion mistook the diagnostic separator for a position, and
the first host control expected the CLI path prefix. Both test expectations
were corrected to match their respective outputs before the successful runs.
No other source or capability changed. Independent acceptance remains with CDC.
