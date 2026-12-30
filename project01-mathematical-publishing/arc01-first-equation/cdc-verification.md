# Arc 01 · Independent composition CDC verification

**Current verdict: accepted locally at a8ba138 · F1 resolved · A1–A7 satisfied · 30 December 2026.**

The appended correction review governs the current candidate. The complete initial failed review below is preserved as historical evidence.

## Initial review · fcf5fa4 · historical open gate

**Gate open · one blocking compatibility diagnostic finding · 30 December 2026**

Reviewer: `/root/cdc/composition`, the fresh independent composition context assigned in the preserved **Independent composition assignment · issued 30 December 2026** in [arc-plan.md](arc-plan.md). Operator-approved provider/model/setting: OpenAI `gpt-6.1-sol`, high, as recorded in the project authorization and dispatch. This runtime does not supply an independent backend identity attestation. The reviewer authored no source and did not assemble the closing packet. CC was `/root/cdc/cc`; CDC assembler/planning owner is `/root/cdc`. This is the authorized Two-Contributor/Autonomous workflow's independent arc gate, not a manufactured CRC role.

Reviewed source **`fcf5fa49e72ca7f880e8e415817323c5cd2c56cd`**, clean `feature/first-equation` at `.worktrees/arc01`, against main baseline `5bacc9cbe7d8ae73c3539d99c91197bdf8100143`. Planning was clean orphan `planning` at **`af26f6359f3a438c32b74b35e5d6b51441e28ab9`** before this report. The source stayed frozen throughout review. This reviewer owns only this report, changes no ledger or index, and makes no commit, push, merge, publication, main edit or Arc 02 advancement.

## Verdict and blocking finding

The two delivered increments successfully compose into generated and C2 equations in an independently installed, fresh mdBook **0.5.4** HTML consumer. Scope, extraction/promotion, literal preservation and private-input controls reproduce. **Overall Arc 01 acceptance remains open** because the specified clear rejection of a genuine incompatible 0.4 host does not reproduce. The supported-host successes do not waive that explicit Arc 01 boundary.

**F1 · correctness-grade, blocking A5 — real mdBook 0.4 input fails before the version-specific diagnostic.** At source `src/main.rs:43`, typed `mdbook_preprocessor::parse_input` deserializes both context and Book before the version check at lines 44–48. A genuine 0.4.52 Book uses `sections`; the 0.5.4 Book requires `items`. Consequently the installed binary reports an internal schema mismatch instead of identifying the incompatible host and required version. `tests/protocol.rs:110–112` changes only the context version on a 0.5-shaped Book, so its passing assertion cannot establish this real-host promise.

The CDC assembler supplied this concrete hypothesis during review. This reviewer independently reproduced it with the actual default host and independently installed current plugin:

```sh
/Users/oubiwann/.cargo/bin/mdbook --version
# mdbook v0.4.52
PATH=/tmp/mathscribe-composition-vfDcSs/install/bin:$PATH \
  /Users/oubiwann/.cargo/bin/mdbook build \
  /tmp/mathscribe-composition-vfDcSs/first-book \
  --dest-dir /tmp/mathscribe-composition-vfDcSs/old-host-output
```

Observed host exit **101**, empty stdout, and plugin stderr:

```text
mdbook-mathscribe: invalid preprocessor input: Unable to parse the input: missing field `items` at line 1 column 2570
```

The host then reports unsuccessful preprocessor exit 1. A separate direct invocation with a true `sections` Book gives the same root cause, while the 0.5-shaped Book relabelled 0.4.52 correctly says `requires mdBook 0.5.4, received 0.4.52`. Thus the issue is specific and non-vacuous. Atomic rejection works; its actionable compatibility message does not. The real 0.4 failure is not reported as 0.4 support being required.

Correction direction: establish the host version before attempting version-specific Book decoding, preserve malformed-input/renderer/atomic-output contracts, and cover a genuine 0.4-shaped payload plus the actual 0.4.52 subprocess beside a successful actual 0.5.4 build. This is diagnosis, not a repair implementation. The finding was sent to CDC immediately before this verdict; CDC subsequently relayed Operator agreement and an authorized planned remediation. No remediation source is covered by this initial report.

## Scope and sources read

Read planning-root `AGENTS.md`; the complete project plan and ledger; the complete design (including opening checks, physical visibility, definition/equation syntax, literals, errors and implementation boundaries); complete arc plan/assignment, ledger, closing report and retrospective; and both child ledgers, CDC verification records and retrospectives. There are two planned delivery slices, with six and seven child acceptance rows respectively. Both are independently closed in their records; none was omitted from the composition walk.

Read every changed Rust implementation and integration test (`src/main.rs`, `markdown.rs`, `data.rs`, `index.rs`, `tests/protocol.rs`, `tests/scoped.rs`), manifest, ignore changes, README, both shipped guides, shipped wayfinding skill, example configuration/SUMMARY and all example Markdown/TOML. The diff from baseline contains 20 changed files. Inspected lock/dependency origins through the manifest, lock and complete Cargo metadata projection. Read the JSON fixture as complete bytes through JSON ingestion, digest/length verification and a full 33-row schema projection of partial, frequency and MIDI fields; no claim to prose-read all JSON payload lines is made.

Applied collaboration-framework, project-management and code-review entrypoints, their applicable Autonomous/two-contributor, independent composition, review-method and ledger/independent-verification contracts, Rust guidance and AP-01–AP-70 review, plus software-design's identity/equivalence lesson. Identity review distinguished equal IDs in disjoint scopes, actual physical definition aliases and distinct locations; source order does not select a winner for a collision. Truncated large reads were recovered in bounded sections before the final assessment. No implementation edits occurred during intake or review.

## Direct reproduction at the frozen candidate

All build/install writes used independently owned disposable roots, with repository/build commands run through `require_escalated`. Main scratch root was `/tmp/mathscribe-composition-vfDcSs`; the sharing guide's literal `mktemp -d` created `/var/folders/_j/0spgkqmj781_drg31_1tzgtr0000gn/T/tmp.hohWnlxCiS`. Neither root is a committed deliverable or a substitute for this report.

From `.worktrees/arc01`, independently executed:

```sh
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/target cargo +1.95.0 fmt --check
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/target cargo +1.95.0 check --offline --locked
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/target \
  MDBOOK_054=/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook \
  cargo +1.95.0 test --offline --locked
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/target \
  cargo +1.95.0 clippy --offline --locked --all-targets -- -D warnings
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/target \
  cargo +1.95.0 metadata --offline --locked --format-version 1
```

All pass. Rust is `rustc 1.95.0 (59807616e 2026-04-14)`. Tests: **18 passed**, zero failed/ignored: one production-resolver unit, eight protocol integrations and nine scoped integrations. Both genuine 0.5.4 host tests execute. Formatter, check and strict Clippy each exit zero. The initial combined gate output was too large to retain in one tool response, so tests and the short cached fmt/check/Clippy commands were rerun for complete observable results; no source changed between runs.

Resolved `mathscribe 0.1.0`, `mdbook-preprocessor 0.5.4`, `mdbook-core 0.5.4` and `pulldown-cmark 0.13.2` all come from the crates.io registry. The lock has 56 packages, all 55 dependencies registry sourced, no path patch. Cached Mathscribe `.cargo_vcs_info.json` pins `d11eb10090bcd088b8a8013c26255ede0318c147`. C2 is **14,344 bytes**, digest **`b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5`**, 33 records, coordinates 1–33. The production-resolver test directly verifies immutable byte equality, logical ID `part1/data/c2.json`, version `unversioned` and schema `json`.

### Installed author route and actual HTML

Followed the shipped skill's links to the actual first-book and sharing guides. Independently installed both tools into a fresh root from cached dependencies, preserving the system installations:

```sh
cargo +1.95.0 install mdbook --version 0.5.4 --offline --locked \
  --root /tmp/mathscribe-composition-vfDcSs/install \
  --target-dir /tmp/mathscribe-composition-vfDcSs/host-target
cargo +1.95.0 install --path . --offline --locked \
  --root /tmp/mathscribe-composition-vfDcSs/install \
  --target-dir /tmp/mathscribe-composition-vfDcSs/plugin-release
```

Both installs pass; fresh `mdbook --version` is **v0.5.4**. The host's locked install warns about yanked `pin-project-lite 0.2.17`, then succeeds; this is disclosed dependency evidence, not a plugin compatibility failure or a release-readiness claim. Offline and owned-target options supplement the guide recipe without changing its dependency versions. Copied the example to a fresh external consuming directory, built with those installed tools, and inspected HTML directly instead of opening a visual reader.

Read the full generated HTML documents through an HTML parser and inspected complete `<main>` content and relevant MathML XML trees:

- `part1/index.html` has exactly one live MathML equation, `I_n = 1200 · log_2((n+1)/n)`. The actual fraction has numerator grouped `(n+1)`, denominator `n`, and logarithm subscript `2`.
- `part1/second.html` has exactly one live equation with numerator `f` subscript `n+1`, denominator `f` subscript `n`, the factor 1200 and log base 2. This is the C2 input-backed formula, not the generated-domain quotient substituted for it.
- Each equation has the bounded focusable region (`role="region"`, `tabindex="0"`, `aria-label="Equation: interval"`). The original four-backtick teaching example remains one code listing with its complete requested Markdown body.
- `part1/definition.html` retains the explanatory prose beginning “The supplied C2 series pairs each partial”; the live definition is absent and produces no equation or TOML listing.

Executed all **five actual shell blocks** from `03-sharing-calculations.md` in their original sequence through the independently installed host/plugin: initial embedded use, extraction with `../data/c2.json`, promotion with `../part1/data/c2.json`, intentional collision, repair, and private-root relocation. All builds except the intended collision succeed. Collision names `maths/harmonics.toml:1:1`, `part1/maths/collision.toml:1:1` and scope `part1`; repair succeeds. All four `before/extracted/promoted/private.math` captures are byte identical. The equation-reference file is byte identical to its original. Private C2 bytes retain the digest above, and neither `book/part1/data/c2.json` nor `book/private` exists after private relocation.

The first XML inspection oracle incorrectly expected parenthesized text for the C2 subscript. Full node inspection showed the correct `f` with `n+1` subscript; the reviewer oracle was corrected, with no product change. A separate definition-removal oracle was corrected to retain the newline that is outside the parser's original fence range. These were reviewer-check corrections, not hidden source defects.

### Separate installed-binary composition matrix

A fresh direct-protocol consumer drove the installed production binary **33 times**, alongside the full suite:

- Generated plus C2 requests in a nested `README.md` whose output path is `index.md`, later-sibling definition, reversed chapter order, multiple requested IDs and same-file use-before-definition all succeed. Restoring only transformed content makes the entire returned Book equal to the original, including chapter names/numbers/parents, nesting and a draft.
- Unrelated Unicode/CRLF prefix and suffix, inline code, invalid Mathscribe inside a longer teaching fence and HTML comment survive byte-for-byte. The suite additionally covers indented listings, escaped openers, adjacent equations and exact CRLF TOML-span mapping.
- Disjoint embedded definitions with one shared ID and different 1200/2400 formulas stay independent under reversed chapters; a sibling outside either scope cannot resolve them.
- All six equal-scope/ancestor combinations of embedded–embedded, embedded–file and file–file conflicts fail even unused. Both locations and affected scope are present, with identical diagnostics under reversed input order.
- A valid earlier chapter followed by unknown calculation, strict-options failure, unsupported operation or active list/quote fence fails nonzero with **empty stdout**. Renderer probes accept HTML and reject EPUB without stdout. Genuine 0.4 shape exposes F1; the synthetic version-only fixture separately confirms the existing version branch.
- A safe defining-file parent reference and mirrored private root publish identical MathML. Absolute/URL/escaping references and private-root symlink escape fail without rejected-target or absolute-root disclosure. Changing the actual private data to zero frequency fails with request chapter, defining file and coordinate; unrelated payload sentinel remains absent. Restoring bytes succeeds again.

The current repository suite supplies additional directly rerun boundary evidence: exact 1 MiB JSON succeeds and one byte over fails; TOML limit; missing/nonregular files; safe custom directory/source config; both-root escapes; missing fields, duplicate coordinates, invalid arithmetic/cycles and malformed TOML cause sanitization. No fake host, service or copied production implementation was used.

## A1–A6 walk and evidence strength

| Row | Independent disposition at fcf5fa4 |
|---|---|
| **A1** | **Retained done.** Slice 01's six-row ledger and independent CDC record at f70d3c4 are complete. Its preserved historical intake lapse is not rewritten as compliant. Current source review and rerun generated/protocol/host tests independently confirm the delivered behavior still applies. |
| **A2** | **Retained done.** Slice 02's seven-row ledger and independent CDC record at fcf5fa4 are complete. Current source and full scoped suite plus installed sharing replay reproduce its capability. This does not claim the historical child review checked the newly found real-0.4 case. |
| **A3** | **Reproduced; ready for done.** Fresh external consumer, independent installed tools, nested generated+C2 HTML, full relevant XML operands, literal listing and surviving definition prose. |
| **A4** | **Reproduced; ready for done.** Fresh guide extraction/promotion/private move preserves references and MathML; independent same-file/later/reversed, disjoint ID and every unused conflict-origin control passes. |
| **A5** | **Open, blocking F1.** Current protocol/literal/containment/guide portions reproduce, including atomic rejection. Genuine 0.4.52 input lacks the promised clear compatibility diagnostic. No acceptance-contract reduction is recommended. |
| **A6** | **Open pending remediation and final gate.** This is the fresh independent review; both child and arc retrospectives exist and are substantive. The initial packet's honest open A3–A6 statuses were correct. Final closure/bubble-up must incorporate F1 and new candidate evidence. |

Child closure facts are retained from the actual reviewed records with their original author/revision. Current Rust tests, installations, host builds, guide replay, HTML/XML and direct matrix are this reviewer's fresh reproduced evidence. The assembler's earlier demonstrations were not used as substitutes for composition execution.

## Bubble-up, ownership and remaining limits

No promised generated/C2, physical scope, forward-reference or author-route capability was silently dropped. Supported-host composition works; one explicit boundary remains undelivered. The project roadmap does not need scope reduction. The stated Arc 01 endpoint, two initial usable increments and source/planning separation remain coherent; planned remediation must address F1 and return a new frozen source candidate for affected independent review. CDC owns planning reconciliation and any ledger/closing-report changes. This reviewer releases this initial report to CDC after writing it, retaining the initial finding and evidence for any later correction review.

P1 is supported by the current nested equation evidence but final Arc 01 closure waits for F1. P6/P7/P12/P15 have reproduced Arc 01 portions, with F1 explicitly attached to P6's host boundary; their later-arc coverage remains open. No P2–P5, P8–P11, P13 or P14 closure follows. In particular actual sibling integration, full many-reading syntax/CLI/cache behavior, packaged distribution, EPUB and reader acceptance, release/publication and Duncan's project acceptance stay open. Live list/quote fences and definition-file/directory symlink aliases are documented limitations. Safe chapter aliases are covered by the existing physical-identity test. No visual-reader, narrow-screen or assistive-technology claim is made from static HTML/XML inspection.

At final verification before writing, source was still clean at fcf5fa4 and planning still clean at af26f63. Only this report is authored by this reviewer; no index or ledger mutation, source repair, remote action or next-arc work was performed.

## Correction review · a8ba138 · 30 December 2026

**Accepted locally. F1 resolved; A1–A7 satisfied for the current Arc 01 candidate.** The initial fcf5fa4 gate failure and all its evidence above remain historical findings, not relabelled successful runs.

Same actual reviewer `/root/cdc/composition`, approved OpenAI `gpt-6.1-sol` high setting and independent nonauthor role; no backend-attestation claim is added. Executed the preserved **Independent composition correction assignment · issued 30 December 2026**. Current source is clean **`a8ba1382c10ef15a3e21494a81eea3324388e67e`** on `feature/first-equation` in the same source worktree. Planning was clean **`b77a6679e6e83e6960ec69853d576ff93b13d950`** before this report update. Source and planning identities were checked again immediately before writing.

Read the complete two-file delta from fcf5fa4 (`src/main.rs`, `tests/protocol.rs`) with surrounding input-boundary code, the complete Slice 03 prompt/plan/ledger/CC closing report/CDC verification/retrospective, amended whole arc plan and A1–A7 ledger, current closing report and extended arc retrospective. Previously loaded project/design contracts and skills remain in force. Slice 03 has two accepted rows K1/K2 and is an expressly approved remediation of the original contract, not old-host support or new arc scope. The current close packet accounts for all three slices and preserves the initial gate failure.

### Source judgment and fresh reproduction

The input boundary now deserializes upstream `PreprocessorContext` together with a raw `serde_json::Value`, checks exact version and renderer, and only then deserializes upstream 0.5.4 `Book`. No alternate 0.4 Book schema or compatibility alias is introduced. Context validation remains typed, and supported Book/Chapter metadata still uses upstream types. Definition collection, processing, rendering and final buffered output remain unchanged. The changed test uses true `sections` input, checks both version numbers and absence of missing-items error, rejects malformed supported `sections` and string-items payloads, and retains a nearby valid supported Book.

Independently ran the same Rust gates with a **new** owned build root `/tmp/mathscribe-composition-vfDcSs/correction-target`:

```sh
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/correction-target cargo +1.95.0 fmt --check
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/correction-target cargo +1.95.0 check --offline --locked
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/correction-target \
  MDBOOK_054=/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook \
  cargo +1.95.0 test --offline --locked
CARGO_TARGET_DIR=/tmp/mathscribe-composition-vfDcSs/correction-target \
  cargo +1.95.0 clippy --offline --locked --all-targets -- -D warnings
```

**All pass: 18 tests, zero failures or ignored tests**, including both real supported-host integration tests, source-path/metadata/literal tests and private-input build. Formatting, check and strict Clippy each exit zero. Rebuilt and installed the actual current source into a separate root, leaving the initial reviewed binary intact:

```sh
cargo +1.95.0 install --path . --offline --locked \
  --root /tmp/mathscribe-composition-vfDcSs/correction-install \
  --target-dir /tmp/mathscribe-composition-vfDcSs/correction-release
```

Installation succeeds. Reused the independently installed unchanged mdBook 0.5.4 host; no reinstall of the host or dependency change was needed. Copied the current source example into a **new external consumer** `/tmp/mathscribe-composition-vfDcSs/correction-book` and put `correction-install/bin` first on PATH:

```sh
PATH=/tmp/mathscribe-composition-vfDcSs/correction-install/bin:$PATH \
  /Users/oubiwann/.cargo/bin/mdbook build \
  /tmp/mathscribe-composition-vfDcSs/correction-book \
  --dest-dir /tmp/mathscribe-composition-vfDcSs/correction-book/correction-old-output
PATH=/tmp/mathscribe-composition-vfDcSs/correction-install/bin:$PATH \
  /tmp/mathscribe-composition-vfDcSs/install/bin/mdbook build \
  /tmp/mathscribe-composition-vfDcSs/correction-book \
  --dest-dir /tmp/mathscribe-composition-vfDcSs/correction-book/book
```

Both actual host versions were checked immediately before their builds. Real **0.4.52** exits **101**, stdout **0 bytes**, plugin stderr exactly:

```text
mdbook-mathscribe: requires mdBook 0.5.4, received 0.4.52
```

The host then reports preprocessor failure; missing-items internals are absent. Real **0.5.4** exits **0** and creates the fresh HTML book. This demonstrates the desired correction without accepting the old host.

Separate direct production-binary checks confirm:

- True old `sections` payload and an old-context/null payload both exit 1 with empty stdout and the required/received version message before supported Book decoding.
- Supported-version `sections`, string `items`, and a Chapter with numeric rather than string content each exit 1 with empty stdout and `invalid mdBook 0.5.4 Book`.
- Malformed JSON, missing context version and a short pair reject with empty stdout and `invalid preprocessor input`; unsupported renderer still rejects explicitly.
- A valid supported generated-equation request succeeds with exactly one JSON Book and no stderr. Restoring only changed chapter content makes the returned Book equal to the original, including all source/output-path, numbering and parent metadata. The original literal listing remains.

Read the complete current `index.html`, `second.html` and `definition.html` with the HTML parser and inspected their relevant XML nodes again. The generated equation has factor 1200, log subscript 2, grouped `(n+1)` numerator and `n` denominator; C2 has `f` with `n+1` subscript over `f` with `n` subscript. Each page has exactly one live MathML equation where requested and the same accessible bounded region. The complete original teaching listing survives. The definition page has its explanatory prose and no live definition/TOML listing. These are current-candidate observations, not inherited XML claims.

### Explicit retention judgment

The complete diff is only 17 additions and five deletions in the two input-boundary/test files. A separate `git diff --exit-code fcf5fa4 HEAD -- src/data.rs src/index.rs src/markdown.rs tests/scoped.rs Cargo.toml Cargo.lock README.md docs skills examples` returns zero. Thus scanner/index/resolver, fixture bytes, guides/skill, example sources, locked dependencies and their semantics are unchanged. The actual host versions are unchanged. The new input path still feeds the same upstream typed Book into the same processing pipeline, and current full tests plus the fresh installed 0.5.4 consumer directly confirm that path.

Accordingly retain the **30 December fcf5fa4** independent guide-install/sharing replay, identical extraction/promotion/private MathML comparisons, unchanged references, private non-copying checks, complete collision/disjoint/forward/reversed direct matrix, immutable C2/dependency projection and hostile-path/literal controls recorded above. Their original date, source and reviewer identity stay attached; they are **not claimed as newly executed guide runs at a8ba138**. Current tests additionally rerun the scoped/resolver/private-root controls. The old genuine-0.4 failure is retained only as historical F1 evidence and is superseded for current acceptance by the fresh corrected-host checks. No unresolved finding undermines the retained successful methods or inputs.

### Current A1–A7 dispositions and final bubble-up

| Row | Current verdict and evidence |
|---|---|
| **A1** | **Accepted done.** Slice 01's original independent six-row closure retained; generated/protocol preservation is freshly rerun on the corrected candidate. |
| **A2** | **Accepted done.** Slice 02's original independent seven-row closure retained; scoped/resolver/private-input suite freshly passes and unchanged guide evidence remains applicable. |
| **A3** | **Accepted done, reproduced.** Fresh installed a8ba138 plugin and actual 0.5.4 external consumer render nested generated+C2 HTML with current XML operands, literal listing and reader prose. |
| **A4** | **Accepted done.** Explicitly retained independent complete guide extraction/promotion and scope matrix, justified by unchanged index/scanner/resolver/fixtures and current full scoped tests through the new input boundary. |
| **A5** | **Accepted done.** F1 is resolved by real old-host and true old-shape checks. Malformed supported data, renderer/metadata and atomic-output checks freshly pass; unaffected containment/literal/author-route evidence is retained with the reasons above. |
| **A6** | **Accepted done.** Fresh independent gate now passes, all three child retrospectives are present, final arc retrospective acknowledges the original authoring/proof gap, and the close packet accurately includes the remediation and preserves broader project boundaries. |
| **A7** | **Accepted done.** Slice 03's independent K1/K2 closure read; this reviewer separately reproduces both actual hosts, true old shape, malformed supported input and all current Rust/composition gates. |

No further blocking finding remains in Arc 01's authorized scope. The original delivery promise composes after the explicitly approved remediation; neither acceptance nor host support was weakened. The three-slice close is honest about why the additional slice was necessary. P1 may now close through CDC's planning reconciliation. P6/P7/P12/P15 have their Arc 01 portions supported, with F1 resolved; their later-arc portions and every broader open obligation named in the initial report remain open. No EPUB/visual-reader/distribution/sibling or project-acceptance inference is added. Duncan's integration/release/project acceptance authority and the no-main/no-remote/no-Arc-02 boundary remain unchanged.

Only this report is changed by this reviewer. Source remains clean at a8ba138; no index/ledger/source mutation or commit was performed. Report ownership is released to CDC for final ledger/close-packet reconciliation and the authorized planning commit.
