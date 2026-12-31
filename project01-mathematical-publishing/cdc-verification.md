# Project 01 · Independent whole-project verification

**30 December 2026 · Technical composition passed at `b443cc188ba3570aa04c103b6d450a85abbbb2d1`. Duncan's project decision remains pending.**

Reviewer `/root/project_reproduction`, fresh independent nonauthor context, assigned OpenAI `gpt-6.1-sol` high under the existing Two-Contributor workflow. This identifies the recorded assignment and settings, not an independently attested backend identity. The assignment is the frozen project [closing report](closing-report.md), planning `3876ab98b91aeee9d7c0bba8f7a96fd87069ebb6`. I reviewed the integrated candidate and independently reproduced its assembled consumer workflow. No material unresolved product defect was found. The three arcs compose into the stated technical definition of done; no criterion needs weakening, deferral or a replacement roadmap arc.

This is the independent technical portion of P5. **P5 as a whole remains open until Duncan records his decision.** This reviewer does not grant Operator acceptance, accept future record assembly, or authorize release/publication.

## Scope, reading and ownership

Main and planning were clean at the exact pins above. I used `git clone --no-hardlinks --no-checkout` from the local repository, then detached the clone at `b443cc1`. All builds, extracted packages, installations, independently authored books, scripts, transcripts, screenshots and renderer outputs are disposable files under `/private/tmp/mathscribe-project-review.joXkFozb`. No checkout, dependency, sibling, personal library or global installation was changed. This file is the sole reviewer-authored planning output; no index, commit, push, merge, tag or registry action was performed.

Read the canonical planning AGENTS, frozen assignment, project plan/ledger/design, all three arc closing reports and independent verification records, and all three arc retrospectives. The final Arc03 governance now exists after its earlier source verdict: the assembler explicitly incorporated that verdict, completed A7 and retained project P5. Mechanical reconciliation confirms **3 arcs / 23 arc rows / 10 slices / 57 child rows**, with each child carrying ledger, closing report, independent verification and retrospective. The existing records preserve the real-host diagnostic failure, later CLI/link/transport failures, package/metadata defects, narrower print failure and copied-literal correction. Their initial failed findings were not silently relabelled successes.

Current public-surface reading covered the manifest, README, all five guides and shipped skill, example configuration and opening/model pages, and relevant production code: protocol/version ordering, prepared two-pass book traversal, scoped runtime/capture/replay/display identity, bounded host data resolution and structural MathML reading. I inspected relevant edition integration tests and Rust anti-pattern guidance. I do not claim a new exhaustive line audit of every current source/test/dependency, or to have re-read all lower-level child transcripts. Collaboration-framework, project-management, Rust and work-verification guidance informed the independent gate and retained-evidence distinctions.

The ownership contract remains coherent: Mathscribe owns schema, evaluation, ordered domains and publications; this plugin owns host paths/scopes, Markdown requests, diagnostics, reuse and edition projection; the explicit finisher owns bounded archive checks/repairs; Plotters independently consumes the shared native document. The EPUB alternative structurally reads the same published mathematics. No secondary evaluator, guessed operands or fabricated reader route was used.

## Fresh gates and packaged consumer

Actual Rust is `1.95.0 (59807616e 2026-04-14)` on `aarch64-apple-darwin`. Host and EPUB renderer are the existing verified 0.5.4 binaries in `/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin`. The ordinary host is genuinely 0.4.52. Locked cached registry dependencies were used offline, without patches.

From the clean detached clone I ran:

```sh
export PATH=/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin:$PATH
cargo +1.95.0 fmt --all -- --check
cargo +1.95.0 check --offline --locked --all-targets
cargo +1.95.0 test --offline --locked --all-targets
cargo +1.95.0 clippy --offline --locked --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo +1.95.0 doc --offline --locked --no-deps
cargo +1.95.0 run --offline --locked --example harmonics-companion
cargo +1.95.0 package --offline --locked
```

All pass. **63 tests**: 9 production-module, 12 CLI, 2 editions, 8 protocol, 29 scoped and 3 companion; none ignored or failed. Companion execution independently prints the expected scalar forward/reverse, grouping, tied and empty reductions and predicate-left means. Package verification succeeds.

The independently built archive has **51 members**, SHA-256 **`f8dabc8dd3b82d55c213a95b2389ae83c9fa2cd5e885b712c52742b803cee49b`**, and exact VCS pin `b443cc1`. Its identity matches the prior accepted arc archive. Complete package inventory and host-filtered metadata confirm **130 non-root registry origins**, no path patch, and the shipped source, tests, data, styles, companion, five guides, skill and staging helper. I extracted it outside the clone and installed **only its files**:

```sh
cargo +1.95.0 install --offline --locked \
  --path /private/tmp/mathscribe-project-review.joXkFozb/unpacked/mdbook-mathscribe-0.1.0 \
  --root /private/tmp/mathscribe-project-review.joXkFozb/install \
  --target-dir /private/tmp/mathscribe-project-review.joXkFozb/install-target
```

Every consumer below uses that installed binary. Actual `supports html`/`epub` succeed, `supports pdf` and malformed no-argument input fail with empty stdout. Actual 0.4.52 building the copied book fails with `requires mdBook 0.5.4, received 0.4.52`, before Book schema decoding. The full fresh suite independently supplies true old-shape/malformed supported-shape, atomic-output, metadata, literal and other-processor controls beside valid current inputs.

## Fresh composition and independent author

A new copied consumer adds an independently written high-precision projection chapter. Each real HTML/EPUB build uses a fresh destination. All **33 supplied frequency/MIDI/name rows**, **32 adjacent intervals**, **128 generated ideal values** and **127 successor values** reconcile with independent Python `1200*log2(next/current)` or `(n+1)/n` oracles within **1e-9 cents**. The fixture is calculated teaching data, not empirical measurement.

The opening eight values are `100,17,18,98.95 cents,22,23,F♯6,90`. A real on-disk source edit `threshold=100 → 90` selects **19–20 / 88.80 cents**, while every projected fixed/raw/derived/generated table stays equal, fixed17 stays98.95, and the repeated key stays22–23/F♯6/MIDI90. Restoring source and changing only frequency18 from1177.3150438526939 to1189.0881942912208 selects **18–19 / 76.38 cents**; exactly intervals17 and18 change. All current values again match the independent oracle. Restoring exact bytes restores base tables and first17. Installed explanations reconcile actual source/input identities, selected coordinates, raw outcomes and actual operands, rather than ideal ratios substituted for those operands.

The installed population trace follows sample2, counts20→80, days1→4 and derived growth2/elapsed3 to rate2/3. Irregular input follows actual successor2→5 despite permuted storage. The current tests additionally reproduce raw98.953 versus displayed98.95 selection, both MIDI predicates, hidden successor25, capture/replay counters and immutable replay versus fresh input.

I independently authored **A culture over four days**, a two-page nested book about invented culture counts12,24,96 on days0,1,4, stored in order3,1,2. It uses all six fences, typed current/next/result/coordinate references, forward definition in the later chapter, materialized LaTeX, a rate table, provenance and literal controls. It selects sample2/day1→4 at0.666667 log units/day. A real source edit0.75→1.10 moves selection to sample1/rate1.000000. No shipped prose or C2 result can make this specimen pass accidentally.

I restored the definition, extracted it to `study/maths/culture.toml` with rebased input and byte-identical request page, and compared complete MathML before/after. Duplicate visible definitions fail naming both origins; a misspelled ID identifies the chapter and nearby name; the corrected book passes. Cutoff0.60 gives a valid empty selection display, while requesting its absent value fails. A private mirrored input remains out of HTML; an escaping input fails without exposing the temporary absolute root. Each failure was paired with repair/success. The installed plugin builds both real editions, finishes its EPUB and that original authored book passes EPUBCheck and actual reader inspection.

## Finished editions and actual point of use

The base/90/frequency audit books each have **11 spine chapters** (10 shipped + independent projection), **20 native maths / 20 structural readings / 14 tables**. Their HTML trees each have **15 pages / 388 local href/src references**. I independently parsed XML and HTML, checking unique IDs, all local target/fragment references, manifest resources, content spine types, nonempty correctly targeted DC identifier and per-item MathML declarations. The EPUB local-reference count is58 per audited book. The culture archive has2 spine chapters,3 native maths/3 readings,1 table and15 local references. All checks pass.

Own finished archive SHA-256 values:

| Consumer | SHA-256 |
| --- | --- |
| base | `f5a85f88bfe4de1abb3b635bfedc21a9b8757839509274c022d9734e204237a0` |
| actual source90 | `4ba362718010ab040ccdcd6a8e805ea3d7de306c409f368e1b2335bdb2615d2b` |
| actual frequency18 edit | `15b0d4b080e2166c3955bbf5ab0a29f10baeace7bf24ff8c28c22cbff822c6b0` |
| original culture book | `8bf10c47effaf86ab52f8931d5d0521d784d8260eac534bd30b92b47bdf2b8f4` |

Finishing leaves raw renderer input bytes unchanged. Independent `java -jar /private/tmp/arc03-reader.cZvq9csi/epubcheck-5.4.0/epubcheck.jar FILE` reports **0 fatals /0 errors /0 warnings /0 infos** on all four. Current tests freshly reproduce existing-output preservation and adversarial typed identifier/nav/archive controls; the earlier arc's additional installed hostile archives remain explicitly retained below.

I personally ran the supplied actual EPUB.js/JSZip3.10.2 reader in nonpersistent WKWebView, reading the fresh archive bytes under its network-blocking CSP: **base390, source90 at850, culture390**. Every spine item renders without page-wide overflow. I inspected the base/edit C2 screenshots: base17–18/98.95 and edited19–20/88.80, unchanged repeated key, native fractions, actual frequency operands and readable complete structural alternatives. The culture screenshot shows the invented counts' derived answer, literals, rule, substitution, selection, table and provenance. Narrow long regions remain individually scrollable; no universal reader/assistive-technology claim follows from these observations.

I freshly challenged the original **population print670** counterexample with the temporary WebKit overflow helper. Document width/full670, content640, all8 equation/table regions width/full640, overflow visible; the screenshot retains complete counts/days/rates and wrapped column headings. Actual C2 navy390 has document/full390 and content350; all5 regions are focusable, with overflowing regions reaching their138/170/131-pixel endpoints. These are actual print-media CSS and programmatic focus/scroll checks, not physical Tab-key operation or printer pagination.

## Real sibling and author routes

I independently `git archive`d actual sibling **`86db201c8dedf670dd8c0c7b634421659ae1e2f6`**, installed its locked source into a private root, then used the shipped helper to stage both legal HTML orders. No mutable live sibling source, pass-through replacement or upstream adaptation was used.

For **each order**, I added a full-domain figure to the staged book, built base, actual source90, restored-source frequency18 edit and byte restoration, and followed the current page's **active JSON download hrefs**. All32 interval and33 MIDI points match independent current-input oracles; the14–24 and20–24 viewport points also agree, including interval24's use of source25. The visible annotation moves17→19→18→17 as expected; source-only90 leaves numerical points equal and restoration restores original points. Actual generated SVG assets and downloaded projections exist. All four author CLI tasks succeed Mathscribe-first and explicitly reject unsupported earlier Plotters in the opposite order with empty stdout. Plotters remains HTML-only.

I followed the current skill and all five guides as wayfinding, inspecting their complete text and local links, and freshly exercised their central installed routes: first dual build, real source/data edits, copyable six-fence authoring, extraction, private input, check/list/explain/references, contextual failure/repair, archive finishing and real paired staging. All current local README/guide/skill targets resolve. I did **not** re-execute all21 shell bodies and four copied guide02 bodies in full: their independently reproduced exact-b443cc1 Arc03 record remains retained. This distinction avoids claiming another exhaustive recipe replay while providing a new author's actual independent book and corrections at project scale.

## Retained scope and applicability

Retain the original independent [Arc01](arc01-first-equation/cdc-verification.md), [Arc02](arc02-many-readings/cdc-verification.md) and [Arc03](arc03-offline-editions/cdc-verification.md) records at their stated revisions, dates and authors. Fresh whole-project reproduction above establishes current assembled behavior; it does not inherit composition merely from child closure.

- **Exact current Arc03 b443cc1 evidence:** all21 shell recipes/four copied Markdown bodies, broader reader/navigation/theme/print matrix, staging new/space/symlink/descendant safety, package exclusion sentinels, installed typed hostile archives and paired permutation/whitespace/sibling-alone checks. The source, dependency lock, shipped inputs/docs/helper/styles and archive identity are exactly the same as this review's candidate. Fresh package, all63 tests, new author, real sibling edits, actual reader and original print counterexample independently corroborate its applicability.
- **Arc02 46a5f80:** detailed81-invocation boundary matrix, scope permutations, diagnostics/privacy, every syntax kind, protocol/literal/native-loader controls, capture/replay/display counters and installed immutable-replay distinction. Current suite freshly reruns those production boundaries; targeted current code inspection confirms the same ownership and captured-base replay mechanisms. Current edition additions preserve those contracts and fresh current consumers confirm their result. Old installed replay is retained, not attributed to a nonexistent new replay CLI command.
- **Neighbor/assistive scope retained through Arc03:** actual Mermaid/local JS, named Admonish failure, adjacent callout/literal Fermata and OTH legacy-helper/native-PNG findings. I did not personally rerun that neighbor matrix. These are the prior explicitly bounded observations, not claims of universal adjacent-tool support. No music was rendered.

No new result undermines those retained methods. Historical errors remain historical: genuine0.4 failure was repaired; unsupported current configurations remain explicit failures; the narrow print/copyable teaching-fence corrections are in the exact reviewed candidate.

## Complete project row walk

| Row | Independent technical disposition and basis |
| --- | --- |
| P1 | **Supported, reproduced:** installed nested first equation, literal listing, actual supported/old hosts and malformed protocol; retained original first-use boundary record. |
| P2 | **Supported, reproduced:** actual100→90 and frequency/restoration builds reconcile prose, selection, selected/fixed worked outputs, LaTeX and unchanged fixed tables. |
| P3 | **Supported, reproduced:** extracted-only dual editions, valid local targets/metadata, native/readable maths, actual base/edit reader and original-author book. |
| P4 | **Supported, reproduced:** registry-only archive install and actual pinned sibling both orders with full-domain active-download/source/input/restore checks; prior same-pin sibling-alone retained. |
| P5 | **Independent portion satisfied; Operator portion pending:** all3 closures,23 arc/57 child rows and preserved findings reconcile; this fresh project composition passes. Duncan's decision is still required. |
| P6 | **Supported, reproduced + retained detail:** fresh full protocol/CLI suite, actual hosts, literals in independent author, real both-order integration; detailed unchanged-byte/CRLF/Unicode/metadata controls retain their attributed prior record. |
| P7 | **Supported, reproduced + retained detail:** current bounded-host/diagnostic tests and new-author private/escape/repair controls; prior comprehensive paired root/symlink/size/arithmetic/privacy matrix retained. |
| P8 | **Supported, reproduced + retained detail:** fresh real source/input/restore identity and current production counter/capture-mutation tests; prior installed permutation/whitespace/immutable replay retained distinctly. |
| P9 | **Supported, reproduced:** independent full33/32/128/127 oracle and actual paired full/viewport/successor25 checks; raw98.953 and both MIDI predicates freshly rerun in current tests and retained prior consumer detail. |
| P10 | **Supported, reproduced:** installed population/irregular lineage, executed companion and current empty/step tests; new culture transfer with meaningful absence and failure/repair independently corroborates. |
| P11 | **Supported, reproduced:** actual native operands, structural alternatives, copyable LaTeX, table metadata/units, target/identifier checks, zero-finding EPUBCheck, named actual reader and exact print670 counterexample after current source edit. Broader unchanged matrix retained. |
| P12 | **Supported, reproduced + retained detail:** own forward definition, unchanged-reference extraction, both-origin duplicate/repair and safe rebased/private data; current scope suite and prior complete promotion/disjoint/conflict permutations retained. |
| P13 | **Supported, reproduced + retained detail:** all six independently authored fences and typed current/next/result/coordinate values, original passage and strict current syntax tests; prior exhaustive kind/invalid-request consumer matrix retained. |
| P14 | **Supported, reproduced:** installed four commands, selected/raw operands, scope/reference inventory, source/data edits, context failures and actual both-order CLI boundary agree with build. |
| P15 | **Supported, reproduced + retained complete recipes:** all five current guide/skill routes resolve and central workflows transfer to an original author with correction/rebuild; exact-current prior full21-shell/four-Markdown replay retained explicitly. |

Fourteen product rows are technically supported without changed criteria. There is no silent drop, implicit deferral, no-op substitution or unresolved adverse finding requiring another arc. P5 requires the separate Operator decision, and parent owns its eventual record/retrospective/ledger reconciliation.

## Reviewer corrections, limits and handback

Reviewer setup/assertion failures were investigated rather than assigned to the product. Initial test PATH selected default0.4.52; correcting it to the prescribed0.5.4 made the full strict gate pass. The initial independent table parser matched only `<tr>` and missed coordinate attributes; it was corrected to parse actual rows. The trace assertion initially omitted the colon in the actual `first coordinate:` label. My extra33-coordinate figure initially retained tick-step1 and correctly hit the sibling's explicit-tick-width diagnostic; tick-step4 made the full-domain specimen valid. The CLI negative oracle was narrowed to the actual `unsupported earlier preprocessor` text. Corrected complete specimens passed. A temporary log-name collision was separated; commands, artifacts and independent checks rather than that overwritten initial log support the verdict. No product source repair or acceptance waiver followed any of these harness corrections.

Offline prerequisites were cached; I did not test a connected first installation or registry publication, watcher detection, universal reader/AT speech, physical keyboard traversal or paper pagination. The finisher is bounded validation/repair, with independent EPUBCheck as a separate gate. The original-author book's table may need region scrolling at narrow width; complete structural readings and data remain reachable, and the shipped example's print styles were freshly checked. Product support remains the documented0.5.4 host/renderer and explicit finishing route.

Immediately before writing, original main and detached clone remain clean at `b443cc1`, planning remains `3876ab9`, and both source/planning indices are untouched. The reviewer releases only this record to the parent for final assembly. Subsequent changes require their own bounded delta review. No project acceptance or release action is inferred from this technical pass.

## Separate bounded documentation addendum · d5ee16a

After the technical verdict above, Duncan selected the README screenshot **How the answer is chosen**. Parent supplied a disposable documentation candidate at `/private/tmp/Mathscribe-project-review.USC9gZ0D/precision-docs`, exact commit **`d5ee16a8b24ab1eddd089203cc25181755ebc38a`**, plus its freshly packaged archive. This addendum reviews only that delta; it does not relabel the full gate as a new all-tests execution at a different revision.

I independently inspected the complete `b443cc1 → d5ee16a` diff: only README text and `docs/images/how-the-answer-is-chosen.png` change. The two-fence literal listing matches the actual precision chapter byte-for-byte (general equation and fixed row17 worked example,6-place display, optional LaTeX). All README local targets/image resolve. I personally inspected the screenshot; title, explanatory prose, actual frequency operands,98.954592 outcome,98.953 cutoff, first18 at all four precisions and selection rule agree with the source chapter and the independently rebuilt baseline page. The screenshot is readable and its alt text describes the shown result accurately.

Complete member/byte comparison against my own baseline archive finds **51 → 52 files**. The only added member is the named PNG; only README and `.cargo_vcs_info.json` differ among original members. The new VCS pin is exactly `d5ee16a`; all code, tests, lock, guides, skill, helper, styles, book source/data and manifest bytes are unchanged. New archive SHA-256 is **`3ebceefe50ec0984a88aef81be0cf890645445ec44fb6efd9d01e1be8f381d8e`**. No rejected earlier screenshot is part of this candidate. Parent's additional test/package executions are parent-attested, not my reruns. The independent exact byte comparison supports carrying the baseline product verdict through this documentation-only change. **Bounded addendum passes**, with Operator/project/release ownership unchanged.
