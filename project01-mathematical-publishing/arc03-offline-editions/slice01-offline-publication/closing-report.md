# Slice 01 · Closing report

## Intake and contract readback

Initial assignment cc-prompt.md and refinement cc-prompt-iteration01.md, first actual refinement pass. No previous candidate accepted. Source began clean at 46a5f802d15865c6e8de622aa76b5fc75a6fb913 on feature/offline-editions. Planning was read at the assigned canonical worktree, with CC writes confined to this report. CDC retains ledger ownership.

Loaded the full issued prompts, slice plan and ledger, arc plan and planning AGENTS. Read project authorization, definition of done, roadmap and guides, and design implementation/edition boundaries, exercise book and reproduction checklist. Read baseline Cargo.toml 1–28, src/main.rs 1–85, prepared.rs 1–215, runtime.rs 1–538, views.rs 1–365, host.rs 1–334, cli.rs 1–433, tests/protocol.rs 1–354, example book.toml 1–23 and SUMMARY.md 1–11. Conditional tests/cli.rs 1–748 and tests/scoped.rs 1–1943 were read in bounded chunks. Read Rust critical rules, EH-01/EH-02, software-design boundaries and knowledge, engineering-methods implementation prompt intake, collaboration-framework Autonomous section and Cargo basics. Initial combined output truncated; source and conditional test files were recovered separately. Cargo dependency change and CLI/runtime signature changes triggered the conditional reads.

The core PublishedMath owns the notation, evaluated operands and complete coordinate domain. The plugin projects its MathML structurally for EPUB and leaves HTML native. The explicit finish command owns archive validation and narrow renderer corrections. The renderer runs after preprocessing, so the preprocessor cannot repair OPF. Data and source scopes, evaluation/cache identity, CLI diagnostics and atomic JSON publication remain in force. Reader verification belongs to root and independent acceptance to CDC.

## Source and decisions

Local source commit 968babea6348af9660892f467fb475f29766cafd, clean source/index after commit. The commit includes the required adjacent Codex and Billo AI trailers. No push, merge, PR, tag, publication or global install.

The EPUB reading preserves MathML token order, explicit grouping, fractions, subscripts, powers, comparisons, approximation and units. Contiguous coordinate runs are compressed losslessly and gaps remain explicit. General-equation labels include the column unit when supplied. The native duplicate is aria-hidden in EPUB, with a visible separately labelled reading. HTML retains native MathML without the duplicate. The copyable companion chapter is checked byte-for-byte against the runnable .rs source. Linking directly to the .rs in EPUB produced RSC-010, so the chapter supplies a portable reading route.

The renderer emits EPUB 2 by default, so the example explicitly selects EPUB 3. The raw EPUB 3 contains duplicate language/creator IDs and a role refinement. The narrow repair retains the creator ID and its aut role and gives the language a fresh unique ID only for the demonstrated shape. Unknown referenced duplicates fail. Unreferenced metadata duplicates can be relabelled. Manifest mathml is added per XHTML item while preserving other properties. ZIP32 directory preflight detects duplicate names before the ZIP library indexes them. The finish command checks bounded members, safe paths, XML, local references and fragments, manifest/spine targets, and creates a new output only after validation and packaging. Input bytes remain unchanged. Output member order is deterministic for the same input, with stored mimetype first. Renderer-generated IDs/timestamps can differ between builds.

## Proposed row dispositions

All rows remain open for independent CDC verification. Evidence below is CC reproduction.

| Row | Proposed status | Evidence |
|---|---|---|
| E1 | proposed-done | tests/protocol.rs checks html/epub negotiation, unsupported renderer and version-before-Book errors. Real dual-edition builds pass. |
| E2 | proposed-done | src/notation.rs tests structural nested fraction/power/log base and unknown structures. tests/editions.rs checks actual native and text, C2 selections 17/19, ideal128, irregular2/5, no-match, units and full domains. HTML lacks the duplicate reading. |
| E3 | proposed-done | src/archive.rs tests zero/one/two metadata authors, ambiguous references, unsafe paths, encoded targets, malformed XML, ZIP duplicates and no output. Real two-author build passes. Raw final EPUBCheck 5.4.0: 9 errors, 2 RSC-005 and 7 OPF-014. Finished: 0 errors, 0 warnings. |
| E4 | proposed-done | Copied example builds HTML/EPUB with local CSS and nested links. Root supplied actual reader and HTML layout checks through CDC. Reader candidate /private/tmp/arc03-cc/candidate2-finished.epub SHA-256 dd8dd67fb6bd2edc8489c2060f802ae5383f980e5c5fe7f101f691afd2dedcbb. CDC owns verification of those checks. |
| E5 | proposed-done | Full Rust gates pass, including CLI/literal/private-data controls. tests/editions.rs rebuilds threshold100→90, then restores and edits the referenced frequency. Selection changes 17→19 and 17→18 respectively, with native operands and text checked. Fixed table stays unchanged for threshold edit. Restore matches baseline. Existing scoped tests independently check numeric oracles. |
| E6 | proposed-done | README gives isolated offline install, copy, build, finish and edition matrix. The real locally installed binary built a copied book. Companion code is copied exactly. Final guide polish and packaged composition remain later slices. |

## Validation

Rust 1.95.0: cargo fmt --check, cargo clippy --offline --all-targets -- -D warnings, cargo test --offline --all-targets, cargo doc --offline --no-deps, and cargo run --offline --example harmonics-companion passed. Tests total 63 (9 binary, 12 CLI, 2 editions, 8 protocol, 29 scoped, 3 companion). The initial full test run exposed existing test assumptions about single-renderer output paths. Updated those paths for mdBook's multi-edition layout. A new ideal128 test initially expected a literal129, which the core represents as 128 plus 1. Corrected the oracle to match the authored structure and reran. Tests now discover mdbook via PATH or MDBOOK_054, with MDBOOK_EPUB_054 available for the edition test. The pinned tool directory was on PATH.

Installed locally with CARGO_TARGET_DIR pointing to the worktree target and cargo +1.95.0 install --debug --offline --locked --path . --root /private/tmp/arc03-cc/install. Actual mdbook v0.5.4 and mdbook-epub 0.5.4 built the copied example under /private/tmp/arc03-cc/final-book. The raw archive is at final-book/book/epub/Between the harmonics.epub. Finished with the installed binary and checked using java -jar /private/tmp/arc03-reader.cZvq9csi/epubcheck-5.4.0/epubcheck.jar. Earlier raw attempt used the default EPUB2 and failed extensively. A direct companion.rs link also failed RSC-010 before the copyable chapter route. The final raw and finished findings above describe the frozen candidate's route.

## Artifacts and discovered issues

No tracked binary artifacts. Temporary evidence is under /private/tmp/arc03-cc, including test.log, clippy.log, final-raw-check.log, companion.log and the candidate EPUB. Earlier candidate-authors.epub remains immutable for the earlier reader checks. The final candidate2 includes the refined reading layout and unit labels. Native EPUB rendering varies by reading system, so visible structural text remains part of the publication route. Third-party preprocessor composition is reserved for Slice02.

## Bubble-up to arc

The promised HTML and EPUB publication route is usable with the pinned tools and explicit finish step. The original core arithmetic and scoped resolution remain shared. EPUBCheck validates the finished package, and root has reported successful actual reader checks. The renderer has a metadata defect and omits mathml properties, now repaired within the documented narrow contract. Installation from the distributable archive and paired sibling acceptance remain Slice02, and full author-guide/skill refinement remains Slice03. Project acceptance remains open for Duncan.


## Iteration02 · Intake

Read cc-prompt-iteration02.md, current slice-plan and ledger in full, CDC frozen968babe review and original E3/archive/validation/return sections. Source clean at 968babea6348af9660892f467fb475f29766cafd. The two pinned CDC witnesses demonstrate missing semantic target checks. Strengthen repair only for DC identifier and XHTML navigation targets, test the production command against both bad inputs and positive/atomic controls. Retain all other package, rendering, arithmetic and reader behavior. Reconcile the report's inaccurate EPUB tool override claim with the committed test.

## Iteration02 · Proposed-done

Source correction committed locally at 553665482630ac3b11f85eb8bd4d4d7542e78176, following 968babea6348af9660892f467fb475f29766cafd. Clean source/index. Only src/archive.rs, tests/editions.rs and README.md changed. Required adjacent trailers present. Planning remains uncommitted by CC.

The unique-identifier must resolve to exactly one direct metadata DC identifier with nonempty text. The single nav manifest item must have application/xhtml+xml media type and resolve to an XHTML html root. Wrong targets fail without repair. These are bounded structural checks. README now explicitly directs independent EPUBCheck for conformance evidence.

The earlier report's claim of MDBOOK_EPUB_054 discovery was incorrect. Committed tests use MDBOOK_054 or PATH for mdbook, and PATH for mdbook-epub. The actual tools used here were independently checked with --version as 0.5.4. No EPUB override was added.

Production finish-epub on the two unmodified CDC witnesses returned exit1, with no output created. Integration tests also mutate the actual raw renderer package for empty identifier, wrong identifier element type and non-XHTML nav root. Each asserts the specific error, empty stdout, unchanged input bytes and absent output. The valid real archive and existing-output controls pass.

Full cargo +1.95.0 fmt --check, clippy --offline --all-targets -- -D warnings, test --offline --all-targets (63 passed), doc --offline --no-deps and run --offline --example harmonics-companion all passed. Local install02 built a fresh copied book with mdbook and mdbook-epub 0.5.4. EPUBCheck5.4.0 on /private/tmp/arc03-cc/candidate3-finished.epub returned exit0, zero errors/warnings. SHA-256 580f56187920ae9d4c597c9fabb5a899ab43bd51184f84494fb8474e0d6c8923. Comparing archive member bytes to candidate2 found identical names and 16 unchanged members, including all 11 XHTML documents and stylesheet.css. Only OEBPS/content.opf differs. Root's previously observed reading/layout evidence therefore remains applicable to the unchanged content, subject to CDC verification.

| Row | Proposed status | Evidence |
|---|---|---|
| E1 | proposed-done, retain | Protocol and routing unchanged, full 63-test suite passes. |
| E2 | proposed-done, retain | Projection and core unchanged, byte-identical XHTML, semantic edition tests pass. |
| E3 | proposed-done, corrected | Exact CDC witnesses now rejected with exit1/no output. Paired real-package controls pass. Fresh EPUBCheck zero errors/warnings. |
| E4 | proposed-done, retain | CSS and all XHTML identical to candidate2, root reader/layout evidence retained for those bytes. |
| E5 | proposed-done, retain | All Rust gates and real source/input rebuild tests pass, arithmetic and CLI source unchanged. |
| E6 | proposed-done, updated | README describes bounded validation and independent EPUBCheck. Tool discovery claim corrected above. |

Bubble-up remains the same usable HTML/EPUB route with explicit finish step. E3's two missing semantic checks are now covered. CDC must independently verify this candidate and decide acceptance. No remote action or planning commit occurred.


## CDC closing follow-through

All6 rows independently accepted at5536654; see [CDC verification](cdc-verification.md) and [CDC retrospective](cdc-retrospective.md). Packaged/paired consumer and full guide duties remain the named subsequent slices.
