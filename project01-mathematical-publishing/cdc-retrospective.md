# Project 01 · CDC retrospective

30 December 2026 · Integrated source `b443cc1` · Documentation follow-up `d5ee16a`

## What changed for an author

The original question survived all three arcs. When successive partials fall within a semitone, do they also land on the same piano key? In the C2 example the first pair below 100 cents is 17 and 18. The first pair sharing a key is 22 and 23. This distinction gave us two independent ways to catch a plausible wrong answer. Moving the cutoff to 90 cents must change the first selection. It must leave the repeated key and a fixed measurement at partial 17 alone.

The [first arc](arc01-first-equation/cdc-retrospective.md) established the real book and the visibility rule. Its suggestion to choose a reader task first carried through to the [second arc](arc02-many-readings/cdc-retrospective.md). We followed eight values through a chapter, moved their definition, diagnosed errors and checked the CLI against the text. The [third arc](arc03-offline-editions/cdc-retrospective.md) then asked whether another author could install the package, copy that Markdown and publish a readable result. The README now shows a closely related question. How can an interval displayed as 98.95 cents fail a 98.953-cent cutoff? The worked example shows the unrounded comparison and the value to six places. The source of the mathematics stayed in Mathscribe throughout.

## Where our evidence was too weak

* **Host compatibility.** An early version-only fixture still had the new book shape. The real old host sent `sections` in place of `items` and failed during decoding. The correction checked the host version first. Later tests kept the actual old binary as a negative control. At project close a shell still picked that binary for a preliminary documentation rehearsal. The three failing CLI tests reported 0.4.52, and all 63 passed with the intended 0.5.4 executable. Include the resolved host path and version in future Rust integration recipes.
* **Author intent.** Markdown context, typed numeric overrides and diagnostics for invisible definitions all survived plausible synthetic inputs. Real links, ambiguous tables and out-of-scope CLI requests exposed the differences. Keep the offending input with the corrected behaviour. Use one case where changing a value must propagate and one where it must stay fixed.
* **Published output.** A valid-looking equation could coexist with invalid EPUB metadata. A table that fit at 850 pixels could lose columns at 670. Passing shell examples missed a broken outer fence in copied Markdown. We reopened the affected checks and exercised the finished archive, narrower layout and literal copy. Repeating a subset at project level is meaningful because the earlier failures tell us exactly what to look for.
* **Distribution.** A clean file list alone said little about what would happen after an author generated a book or placed private data beside it. Sentinel files tested that case. Conversely the new screenshot belongs in the package. Comparing every member of the two archives separated the new image, README and Git metadata from the unchanged implementation and examples.

## Handoffs and follow-through

All ten slice and three arc retrospectives are present. The first arc recorded an intake order lapse. A later truncated skill read was recovered after work had begun. Subsequent handoffs used smaller reads and an explicit receipt before editing. That is evidence of a procedural change. We cannot measure the effect on error rates from this project. The second arc's closing document was also reconciled later. At project level the review assignment and candidate were recorded before review, with a separate verdict and operator decision.

The most useful future change to the collaboration checklist would be to name the actual consumer and a failure that a passing lower-level test could hide. For the Rust guide, record executable selection alongside compiler selection when tests launch external programs. Both are suggestions. No shared skill or memory was edited. These observations do not rank models or generalise from one project to other teams.

The [independent review](cdc-verification.md) distinguishes fresh execution from evidence retained after checking scope. The [closing report](closing-report.md) records the decision still owed by the operator. Wider reader support, physical printing and distribution require their own evidence.
