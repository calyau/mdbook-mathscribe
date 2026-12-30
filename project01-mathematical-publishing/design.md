# Design review · A calculation a reader can follow

**Proposal · 30 December 2026** · [Roadmap](project-plan.md) · [Project acceptance](ledger.md)

The product is an mdBook preprocessor. A chapter asks for a view of a calculation. The same document can serve a single inline value in Part I, a worked substitution in a sidebar and a full selection rule in Part II. Authors can write those passages in any order.

## What was rehearsed

I compiled a temporary Rust consumer against [Mathscribe 0.1.0 at d11eb10](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147) with Rust 1.95. The consumer resolved the actual [chapter fixture](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147/tests/fixtures), evaluated the source, changed only `threshold = 100` to `threshold = 90` in a second parse, and compared the worked result with replay. It also used the ideal and population examples. The consumer wrote **already expanded Markdown**. This isolates the renderer from the proposed syntax. No released plugin, preprocessor parser or production cache was involved.

| Observation | Consequence |
|---|---|
| A pass-through JSON capture saw mdBook 0.4.52 send `sections` and 0.5.4 send `items`. The latter invoked the helper separately for HTML and EPUB. | Pick one host protocol deliberately. Test the actual installed binary and the build command. A decoded library object in a unit test cannot establish host compatibility. |
| Both supplied `source_path = study/README.md` and `path = study/index.md` after index processing. The example inline braces and fenced text survived links processing. | Use the source path for finding files. Test an actual README and inspect the generated links. |
| mdBook 0.5.4 copied `study/data/c2.json` and `study/calculations/harmonics.toml` under `src` into HTML output. | Treat a book’s source tree as public. The demo may ship its fixtures. A book with private inputs needs a separately configured data root and output inspection. |
| The five chapters contained 12 MathML elements and two tables in both HTML and the extracted EPUB 3 spine with mdbook-epub 0.5.4. The opening page rendered in WebKit at 1280 and 390 CSS pixels, with four fractions and no page-wide overflow. | Use native MathML as the HTML baseline. Keep long worked equations individually scrollable and keyboard reachable. Check the end of each equation on narrow screens. |
| An explicit `pairs/README.md` link became a nonexistent HTML target. `pairs/index.md` survived as a broken Markdown target in EPUB. A link to `pairs/index.html` resolved in both outputs in this fixture. | Resolve and check actual links in each edition. Avoid a blanket rewrite of user-authored URLs. |
| None of the five EPUB chapter manifest items carried `mathml`. The package also reused `epub-creator-0` for language and creator. | Treat that EPUB as diagnostic evidence. Check these separately from correct XHTML. Native EPUB support remains unproven. No reading-system verdict was obtained. |

The original [Fermata experiment](https://github.com/music-comp/mdbook-fermata) offers a useful pattern for offset-based replacements, subprocess I/O and a real nested book. Its PNG path conventions cannot decide the text and MathML questions here.

## Compatibility and distribution

| Layer | Proposed starting point | What to check |
|---|---|---|
| Provider | `mathscribe` 0.1.0, Rust 1.95, edition 2024 | Use an external path patch for development and assert the resolved manifest with `cargo metadata`. The version-specific crates.io endpoint returned 404 during the review. Check again at packaging. |
| Host | `mdbook` and `mdbook-preprocessor` 0.5.4 | Put a known 0.5.4 binary first on the fixture PATH and record its version. This Mac’s default `mdbook` is 0.4.52. Inspect the context version before assuming its book layout. Make any 0.4 support an explicit decision. |
| EPUB tool | `mdbook-epub` 0.5.4, EPUB 3 | The cached renderer manifest declares Rust 1.96 for building the tool. Use a verified prebuilt binary or a separate toolchain. Keep the plugin’s own minimum version independent. |
| Distribution | Versioned dependency, reproducible Cargo lock and installation from an extracted local archive | Recheck the actual dependency source. Before provider publication a patched build proves local composition only. Require a clean unpatched build for the registry-ready claim. Do not bake a sibling checkout path into the shipped manifest. |

A development invocation can pass a local path explicitly, for example `cargo --config 'patch.crates-io.mathscribe.path="../mathscribe"' ...` with the path resolved for that Cargo invocation. Prefer an absolute caller-supplied path for isolated tests. Check the resolved revision, normal dependencies and what survives packaging. The plugin should avoid requiring Plotters, a music library or a TeX engine.

## Opening checks

Start with the provider’s `tests/fixtures/ideal.toml` copied unchanged into `src/part1/calculations/ideal.toml`. Point `src/SUMMARY.md` at `part1/README.md`. The book configuration and the chapter below are **proposed inputs** for the first increment.

```toml
[book]
title = "Between the harmonics"

[preprocessor.mathscribe]
command = "mdbook-mathscribe"
after = ["index", "links"]

[output.html]
```

`````markdown
# Where do consecutive harmonics get closer?

```mathscribe
calculation = "calculations/ideal.toml"
display = "equation"
expression = "interval"
```

Here is how the author asked for that equation.

````markdown
```mathscribe
calculation = "calculations/ideal.toml"
display = "equation"
expression = "interval"
```
````
`````

Call the executable directly with `supports html`, an unknown renderer, a valid recorded request, malformed input and a failing book. A supported probe exits zero. An unsupported probe exits nonzero. Reserve stdout for the single serialised transformed Book on success. Errors go to stderr with nonzero exit and no partial book. Enable EPUB only when it has a working route. Then run `mdbook build`. Check `part1/index.html` for **one** live MathML equation, base 2, the quotient `(n + 1) / n`, one literal inner fence and no duplicated transformation. Include another chapter and a draft to exercise traversal before adding C2.

## Author contract

Use ordinary prose and exact `mathscribe` TOML fences. One file reference per use avoids dependence on chapter order. Require a quoted TOML path in blocks. Inline form is `{{#mathscribe PATH SELECTOR [OPTIONS]}}` with one non-whitespace relative path token or a double-quoted TOML string. Recognise the full directive in one eligible span. Use whitespace-separated options `precision=0..15` and `variant=NAME`, at most once each. Reject unsupported options and trailing tokens. Define identifiers by the core’s naming rules and reserve colons for the selector grammar. Dots always belong to input paths.

| Inline selector | Mathscribe 0.1 operation | Reader sees |
|---|---|---|
| `param:threshold` | `ValueRef::Parameter` | Effective value. The author supplies “cents” for an unlabelled parameter. |
| `first:first-below` | `SelectedCoordinate` | The first qualifying coordinate, independent of the path used for the ordering key |
| `field:first-repeated-key:midi.name` | `SelectedField` with `RowOffset::Current` | The input’s spelling, here F♯6 |
| `next:first-repeated-key:partial` | `SelectedField` with `RowOffset::Next` | The next ordered coordinate from the input field, here 23 |
| `result:first-below:interval` | `SelectedColumn` | The derived value with its unit exactly once |
| `field-at:22:midi.number`, `result-at:17:interval` | `Field`, `Column` | A deliberately fixed lookup, unchanged when a selection moves |

Use `publication().resolve(...)`. Keep numbers, text and integers typed until presentation. Default to the core’s two-place display for ordinary binary64 values. A first match with a missing requested column at that coordinate is an error. Explicit precision on a parameter changes presentation only. Never label a variable cutoff “a semitone” when it can be 90 cents. Escape prose for the final HTML or XHTML text context, including Markdown punctuation that could otherwise become links, emphasis or directives. Do not double-escape already rendered fragments.

All fences require `calculation` and `display`. Reject unknown keys, duplicated options, invalid combinations, nonintegral coordinates, missing names and invalid precision. A block may choose a declared variant. In the table example the reserved word `coordinate` means the ordering key. An input field actually called `coordinate` can be addressed with `field:coordinate`. Preserve the following small vocabulary.

| Display | Required fields | Optional fields and meaning |
|---|---|---|
| `equation` | `expression` names a derived column | `Publication::equation` gives the general statement. No row or precision. |
| `worked-example` | `expression` and `at` | `at` is an integer coordinate or a named selection. Resolve its first coordinate, then call `worked`. Optional `precision`. |
| `selection` | `selection` | `Publication::selection` prints the predicate and first result or the core’s explicit empty statement. |
| `table` | `caption` and nonempty ordered `columns` | `coordinate`, `field:PATH` and `column:NAME` map to `TableColumn`. Optional inclusive `range = [lo, hi]` and `precision`. |
| `provenance` | No additional required field | A compact source note from `provenance()`. Include document ID, schema, software, effective parameters, input kind, digest and display precision. Hide absolute paths. |

For each mathematical display offer native MathML with optional companion LaTeX source, both from the same `PublishedMath`. Show the expression’s actual substitution, with original grouping and the approximation sign. Never parse the displayed formula to recover a value.

### A comparison without duplicating a document

Proposed book-level variants hold named scalar overrides only. They do not declare calculations. Reject unknown, nonnumeric or nonfinite overrides, unknown variants and duplicate bindings. A definition not referenced by a chapter has no effect.

```toml
[preprocessor.mathscribe.variants.narrow]
threshold = 90
```

````markdown
At {{#mathscribe calculations/harmonics.toml param:threshold variant=narrow}}
cents, the answer moves to partial
{{#mathscribe calculations/harmonics.toml first:first-below variant=narrow}}.

```mathscribe
calculation = "calculations/harmonics.toml"
display = "worked-example"
expression = "interval"
at = "first-below"
variant = "narrow"
precision = 2
```

```mathscribe
calculation = "calculations/harmonics.toml"
display = "selection"
selection = "first-repeated-key"
```
````

Every variant starts from the base capture. Two consecutive references with different variants must never inherit one another’s overrides. The independent edit test still changes the actual TOML, rebuilds in a new process, and compares that result to the earlier replay.

### Literal text and empty results

Transform only eligible author requests. Work against original source offsets from a Markdown parser compatible with the chosen mdBook version. Collect non-overlapping spans once, splice unchanged bytes around them and never scan generated output. Check tabs, Unicode before a directive, CRLF, adjacent directives and outer longer fences. Ignore inline code, indented code, other languages, literal nested examples, escaped openers, link targets and raw HTML. Test inline HTML text between paired tags separately. Preserve unsupported containers or reject live syntax there with a located error. Document the choice. Start with prose paragraphs and standalone blocks. Add admonitions only through a tested ordering route.

An existing selection with no hits is a legitimate mathematical result. A selection display explains absence. A sentence requesting a specific missing match or a worked example anchored to it fails with `NoMatch` and a suggestion to use a selection display. Unknown names and invalid arithmetic are distinct errors. Empty tables preserve headings and explicitly report the empty range. Do not invent a zero, drop a failing operand or promote a later visible match.

## Implementation boundaries

1. **Book traversal.** Retain the context and process all nested chapters. Resolve a chapter against `ctx.root`, the configured book source directory and `Chapter::source_path`. Drafts without a path and without requests pass through. Reject a request with no defensible base. For content already expanded by links, document that paths resolve from the containing chapter’s source directory. Report positions in the input actually received. Preserve all unrelated chapter metadata, nesting and names.
2. **Resolution.** The basic public demo stores inputs under the source root. For a separate configured calculation root, restrict both the calculation and data to that root. Resolve the calculation relative to its chapter, and the data relative to the calculation using `DataRequest::resolved_path()` with the corresponding host base. Canonicalise and check component containment at both hops, including symlinks. Allow a safe `../data` from a nested directory. Reject absolute paths, network locations, missing files and escapes. Apply bounded reads to regular files. The core limits TOML to 65,536 bytes and JSON to 1 MiB. Do not expose unrelated paths or payloads through errors or provenance.
3. **Evaluation.** Give `Document::parse` a stable book-relative location and the exact TOML. Use `evaluate_generated` for a finite domain or `evaluate` with a host `DataResolver` returning the correct `InputSource` bytes, logical ID, version and schema. Distinguish publication labels from validation. Preserve the original data order in origins even after the core sorts rows. A change to external bytes requires a new evaluation. Calling `replay` on the old capture cannot reread them.
4. **Reuse.** Within one invocation capture each logical dependency once. Cache a base by logical location, actual document and input identity, generation spec where applicable and host labels. Equal document IDs in different directories must remain independent. Use sorted override names with their finite binary64 bits for variants. Use `replay` once per distinct effective override set and `with_display_settings` for each precision. Reuse a view only with matching settings. The public run ID includes location and display precision. A different ID need not indicate new arithmetic. Test counters at resolver, evaluator and replay boundaries. No cross-process registry or persistent cache in Project 01.
5. **Projection.** Ask `Publication::table` for the intersection of requested column domains. Use scoped headers, a caption, escaped labels and cells, and unit labels exactly once. For the final raw observation use a separate raw table. A mixed table cannot invent an interval at 33. Use `series` and `annotation` as independent test oracles for coordinates and visibility. The graph is the sibling’s responsibility.
6. **Failure.** Include the renderer, chapter path, request line and column, option, book-relative calculation path and the core error. Add the input field, coordinate, original row position or TOML literal byte span when available. Map byte positions to user-facing locations carefully. A TOML literal span differs from a token offset in decoded text. Never fabricate a precise location when only a chapter or document is known. A failed build must not emit a partially successful book or reuse a stale generated page as new evidence.

### Editions and adjacent tools

HTML uses a bounded block wrapper, focusable horizontal scrolling when needed, semantic tables, local CSS and no network-dependent typesetter. Test narrow and wide screens, light and dark themes, keyboard reachability, print output and actual spoken or textual alternatives. Avoid publishing a second reading of the same formula to assistive technology. Escape angle brackets, ampersands, braces, quotes, pipes and Markdown punctuation in the correct context. A code listing that shows LaTeX must remain copyable. A forbidden XML character is an error.

For EPUB, inspect each XHTML spine item with an XML parser and match its manifest entry. Check [EPUB 3.3 embedded mathematics](https://www.w3.org/TR/epub-33/#sec-xhtml-mathml) and the [manifest vocabulary](https://www.w3.org/TR/epub-33/#sec-mathml). Native output needs appropriate per-item declarations, unique IDs, working local references, validation and an actual reader test. A preprocessor runs before archive creation. It cannot promise that a renderer will write an OPF property. Prefer a compatible renderer. If the gap persists, compare an accessible offline alternative carrying the named expression, actual operands, unit and result with a renderer correction. Require a documented edition decision and retain both findings. A raw TeX string alone is insufficient as a reader-facing alternative.

For callouts, test `mdbook-admonish` in a disposable book with the chosen renderer versions. Prove which tool sees the inner fences before documenting an order. A portable baseline is an ordinary math block adjacent to a callout. A nested form needs its own demonstrated path. Rehearse the OTH order with `index`, `links`, neighbouring Mermaid or Fermata code and its EPUB path helper. Require unchanged unrelated spans at the plugin boundary. Inspect the end product separately. Never modify the book repository as a precondition for these tests.

## The exercise book

**Between the harmonics** begins with questions a pianist can answer at a keyboard. Its later chapters expose the arithmetic and try to break an attractive but incorrect interpretation. The final page changes disciplines. A student can skip all the worked equations and still follow the questions.

| Chapter and fixture | What to ask the reader | Views, controls and expected result |
|---|---|---|
| 1 · How close is close? `chapter65/calculations/harmonics.toml` | Which pair is closer than one semitone? What changes if the cutoff is 90 cents? | One source in prose, selected worked rows, a fixed table for 16–19 and an explicitly labelled comparison. Expect 17–18 at 98.95 and 19–20 at 88.80. The same table answers a third question at 95 cents, starting at 18. |
| 1.1 · Two partials, one key. Nested `pairs/README.md` | Does crossing that threshold mean both notes round to the same key? | Resolve both actual field offsets and the selected interval. The first equal pair is 22–23, F♯6, MIDI 90, 76.96 cents apart. Matching lower indices are 22, 25, 28, 30. Show 20–24 with 25 still supplying the last numerator. |
| 2 · How the answer is chosen. Reuse the first document in another chapter | Why does the score say 98.95 cents yet reject that row at 98.953? | Display equation, selection, 2- and 6-place worked forms and optional LaTeX. The actual row 17 value is about 98.954592. The first hit is 18 at precision 0, 2, 6 and 15. A comparison of two-place strings would give 17. |
| 3 · Beyond the data. `ideal.toml` | Why can a formula give an answer at its final index? | Compare 33 supplied observations and 32 intervals to 128 generated values of `1200 * log2((n + 1) / n)`. The first 32 agree within 1e-9 cents. Work index 128. A separate `next(n)` case ends at 127. Show a source note for each document. |
| 4 · Counting doublings. `population.toml` and its permuted JSON | Which observation interval shows slower growth? | Compute derived dependencies `growth / elapsed`. Rates 1 and 2/3 give sample 2, days 1–4. At cutoff 0.60 there is no match. At scale 2 the rates are 2 and 4/3. Keep a no-match statement in the positive fixture and a missing result reference in a failing fixture. |
| Appendix · Reading the evidence | Can the reader reproduce it, and can an author teach the syntax literally? | Show an escaped directive, longer fence, materialised LaTeX, book-relative provenance, repeated use across chapters and a copyable Rust companion. Keep the runnable source and the rendered findings linked. |

The initial five-chapter rehearsal omits the appendix. A separate draft authoring specimen uses 15 live blocks and 18 inline references plus literal controls. Its TOML and named references were checked against the fixtures. These counts describe the draft, not an additional acceptance requirement. The actual plugin fixture should be versioned in the source repository with each new capability. Use a machine-checked build to compare the edited and original outputs. It is fine for authored prose, CSS and equations to be arranged differently across editions as long as they convey the same quantities.

### Companion exercises and API limits

| Challenge | Check and owner |
|---|---|
| Scalar and named calculation | Use `Expression::evaluate_record` and `ScalarCalculation` in a tested Rust example. Reverse the ratio to reverse the sign. Trace literal grouping and the labelled result. A listing in a Rust fence must stay a listing. |
| Irregular measurements | Feed permuted coordinates 2, 5 and 9 without a declared unit step. Worked row 2 uses 5, and the symbolic rule uses a successor. Declaring step 1 now fails. Check original versus ordered position. |
| Selection versus aggregation | `DocumentSelection::rows()` exposes matches and `mean()` averages the predicate’s **left-hand** values. In the rehearsal, `interval < threshold` and `threshold > interval` selected the same 112 of 128 ideal intervals at 100 cents. The first mean was 31.32604729470978 cents. The second was exactly 100. Do not translate this to an arbitrary result-column mean. Schema 1 has no `mean(...)` expression. |
| A tied minimum | Reproduce the [typed reduction example](https://github.com/calyau/mathscribe/blob/d11eb10090bcd088b8a8013c26255ede0318c147/docs/guides/04-selection-aggregation.md) using `SeriesCalculation` and `SelectionEvaluation`. For 6, 2, 6, 9 filtered above 4 expect count 3, minimum at coordinate 1, maximum at 4, mean 7. Above 9 expect count zero and absent extrema and mean. Exercise this through a tested companion, without a second evaluator inside the preprocessor. |
| Rebuild truth | Permute JSON rows, add insignificant whitespace, then change just the frequency at 18. Permutation preserves sorted values. Whitespace changes the input digest. Only intervals 17 and 18 depend on that frequency. Captured replay preserves the old input and a fresh build sees the new one. |
| Failure controls | Exercise cycles, duplicate coordinates, absent or nonnumeric required fields, zero denominator, invalid logarithm, unknown override, generated count 4097, unavailable worked row, reversed range, precision 16, an unsafe path and hostile text. Pair each failure with a nearby success so a blanket rejection cannot pass. |

## Reproduction checklist for the eventual plugin

1. Record source pins, dependency origins, tool versions, renderer names, configuration and fresh output roots. Preserve plain and escaped examples, the actual JSON handshake and host exit codes in tests.
2. Run the real book from an independent consuming directory with a fixed external-file tree. Verify DOM and XHTML by chapter and coordinate. Use the public API and an independent logarithmic-ratio oracle. Compare all 33 input rows and all 32 adjacent intervals, rather than only the first hit.
3. Change only the default threshold from 100 to 90. Record a document digest change, equal input digest, moved prose, selection, substitution and optional figure annotation. The general rule, all raw values, interval values, the 16–19 table and equal-key result stay fixed. A replay and an edited source have different provenance even where they display the same number.
4. Rebuild after editing only a referenced data file. Repeat with a fresh directory and compare semantic results. Keep automatic serving or file-watching claims separate until the chosen host really detects that change.
5. Repeat with an installed archive, the same local inputs and no network access. Check generated ZIP members, manifests, alternatives, chapter links and a named reading system. Test the real sibling alone, this plugin alone, then both orders. A pass-through stand-in can test preservation early but cannot close the joint criterion.
