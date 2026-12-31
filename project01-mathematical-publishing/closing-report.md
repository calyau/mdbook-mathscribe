# Project 01 · Publishing mathematical explanations in mdBook

**Accepted and closed · 30 December 2026 · All 15 criteria met**

Duncan requested integration of Arc 03, a push of main and planning, then whole-project independent verification and close-out. The independently reviewed implementation is [main at b443cc1](https://github.com/calyau/mdbook-mathscribe/commit/b443cc188ba3570aa04c103b6d450a85abbbb2d1). It is the exact accepted Arc 03 tree. A fast-forward from `46a5f80` and an atomic push advanced main and [planning at 67a88ad](https://github.com/calyau/mdbook-mathscribe/commit/67a88ad0ce443cd0d04a3aeb2a599ae066088e63). Both remote hashes were read back. Subsequent project closure records are on the planning branch. No release or registry action is part of this decision.

## Acceptance question

Can a second author install the packaged plugin, change a calculation once, and trust the resulting values and explanations in the offline book? The [project plan](project-plan.md), [design](design.md) and [ledger](ledger.md) define the obligations. The [publishing guide](https://github.com/calyau/mdbook-mathscribe/blob/b443cc188ba3570aa04c103b6d450a85abbbb2d1/docs/guides/05-publishing-and-sharing.md) is the consumer route. The [independent verification](cdc-verification.md) answers yes for the documented toolchain. It walks all fifteen criteria and identifies which earlier evidence still applies.

## Integrated history

| Accepted work | Main ancestor | Arc rows | Child rows | Finding to carry forward |
|---|---|---:|---:|---|
| [01 · First equation](arc01-first-equation/closing-report.md) | `a8ba138` | 7 | 15 | The real older host sends a different book shape. Check the version before decoding it. |
| [02 · Many readings](arc02-many-readings/closing-report.md) | `46a5f80` | 9 | 24 | Link contexts, numeric overrides and diagnostics need testing through the actual host, including an out-of-scope use. |
| [03 · Offline editions](arc03-offline-editions/closing-report.md) | `b443cc1` | 7 | 18 | Verify the finished archive, print width, installed package contents and examples copied from the guide. |

I confirmed the ancestry, inspected the three closures and counted 23 completed arc rows and 57 completed child rows across ten slices. Each arc and slice has a ledger, closing report, independent verification and retrospective. The earlier reports describe the state at that point in history. Integration supersedes their local branch status.

## Technical disposition

The reviewer worked from a detached clone at `b443cc1`. The assignment and original acceptance checklist remain available in planning commit `3876ab9`. The [independent report](cdc-verification.md) records the fresh runs, corrections to the test setup, retained evidence and a separate review of the documentation change. I reviewed those results against the project ledger and accept the technical findings. No unresolved defect requires another arc. The [retrospective](cdc-retrospective.md) records lessons and follow-through.

| Criteria | Result |
|---|---|
| P1, P6 | The installed plugin built a real nested book. Supported and older hosts, malformed inputs, protocol and literal preservation passed their respective checks. |
| P2, P8, P9 | All 33 supplied rows, 32 intervals, 128 ideal values and 127 successors agreed with independent calculations. Moving the cutoff from 100 to 90 cents changed the first pair from 17–18 to 19–20. Editing only frequency 18 affected exactly two adjacent intervals. Restoration recovered the original results. |
| P3, P11 | Four finished EPUBs passed independent EPUBCheck with zero findings. The reviewer inspected base, edited and newly authored books in EPUB.js with WKWebView, checked local targets and reproduced the repaired 670-pixel print layout. |
| P4 | A registry-only package installed outside the checkout. Both HTML orders with real mdbook-plotters `86db201` passed after source edits, input edits and restoration. Active download links and the hidden successor were checked. |
| P7, P12 | A new author moved a forward definition into a shared file. Duplicate definitions, misspellings, private input, an escaping path and a requested missing value exercised failure and recovery. |
| P10 | Irregular successors, population rates, empty selections and the Rust companion passed. An independently authored example with synthetic counts reproduced selection and rate changes. |
| P13, P14 | Six fences, typed references and four author commands agreed with installed builds. Both HTML preprocessor orders work. The author CLI requires Mathscribe before Plotters. |
| P15 | The reviewer followed the skill and five guides through an independent example. Arc 03 retains the complete 21 shell blocks and four Markdown replays. The new README excerpt and PNG received a separate check. |
| P5 | Independent verification passed. Duncan formally accepted Project 01 on 30 December 2026. |

The production review used Rust 1.95.0 and real mdBook and mdbook-epub 0.5.4 binaries. Formatting, checking, strict Clippy, strict rustdoc, 63 tests, the companion and packaging passed. The supported EPUB route includes `finish-epub` and separate validation. The paired Plotters route is HTML-only. Reader observations are specific to the tested configurations. Physical printing, universal assistive technology support and a connected installation from a public release were outside this assessment.

## A new author exercise

I reproduced the integrated package in a separate clean clone and installed it from the unpacked archive with Rust 1.95.0, offline and locked. Its SHA-256 agreed with Arc 03 and the whole-project reviewer. In a temporary book, *The first octave*, the opening chapter used a definition on a later page. The question was which step of C⟨5⟩ or C⟨4⟩ crosses an octave, counting the starting C as zero.

The calculation was `n * 1200 * log2(numerator / denominator)`, with `n` from 1 through 3. A variant changed the ratio from 3/2 to 4/3. The selection used `span > limit`. I edited only the limit in a second copy and independently checked the prose in HTML and the finished EPUB against the logarithm. Both EPUBs passed EPUBCheck 5.4.0 with zero warnings or errors.

| Limit in cents | First fifth-stack crossing | First fourth-stack crossing |
|---:|---|---|
| 1200 | Step 2 at 1403.91 cents | Step 3 at 1494.13 cents |
| 1405 | Step 3 at 2105.87 cents | Step 3 at 1494.13 cents |

The fixed second steps remained 1403.91 and 996.09 cents. The nested page linked to the calculation in each edition. This exercised a definition, a parameter variant, a selection, fixed coordinates, an equation, worked examples and tables outside the shipped corpus. The temporary study is supplementary evidence. It makes no change to the OTH book.

## Requested documentation follow-up

Duncan asked for GitHub topics and a screenshot like the one in mdbook-fermata while the integrated source was under review. I verified 11 topics on GitHub. A separate documentation commit `d5ee16a8b24ab1eddd089203cc25181755ebc38a` adds the chapter capture and excerpt to the README. The implementation and book are unchanged. The image is a native WebKit capture of the shipped `part1/precision.html`, built with the installed plugin at 1088 × 660 in mdBook’s Navy theme. The capture matches Duncan’s chosen PNG byte for byte. The prose, MathML and worked substitution all come from the rendered chapter. I checked its GFM listing against the source, resolved its local links and recomputed 98.954592 cents at partial 17 from the C2 data. The first interval below 98.953 starts at partial 18.

| Rust 1.95.0 offline locked package | Members | SHA-256 |
|---|---:|---|
| Integrated `b443cc1` | 51 | `f8dabc8dd3b82d55c213a95b2389ae83c9fa2cd5e885b712c52742b803cee49b` |
| README `d5ee16a` | 52 | `3ebceefe50ec0984a88aef81be0cf890645445ec44fb6efd9d01e1be8f381d8e` |

I compared every uncompressed member. Only `README.md` and Cargo’s generated Git identity changed, and `docs/images/how-the-answer-is-chosen.png` was added. A preliminary documentation rehearsal resolved an older mdBook from PATH and three CLI tests rejected 0.4.52. With the resolved mdBook and mdbook-epub 0.5.4 tool directory first, `cargo +1.95.0 test --offline --locked --all-targets` passed all 63 tests against the unpacked follow-up package. The original arc reports retain their historical package inventories.

## Operator decision

On 30 December 2026, after the whole-project review and the README addendum, Duncan gave formal acceptance.

> I formally accept mdbook-mathscribe Project 01!

This closes P5 and all of Project 01. The accepted source is [d5ee16a](https://github.com/calyau/mdbook-mathscribe/commit/d5ee16a8b24ab1eddd089203cc25181755ebc38a), including the implementation at `b443cc1`. The [review](cdc-verification.md) records conditions at handback, before this decision. All 15 project criteria, 23 arc rows and 57 slice rows are complete.

Duncan requested that main and planning be pushed and that preparation for the first release begin. Tagging and publication remain separate decisions.
