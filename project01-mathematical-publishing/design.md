# Design review · A calculation a reader can follow

**v1.2 · Authoring decisions and implementation proposals · 30 December 2026** · [Roadmap](project-plan.md) · [Project acceptance](ledger.md)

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

Start with the provider’s `tests/fixtures/ideal.toml` copied unchanged into `src/part1/maths/ideal.toml`. Point `src/SUMMARY.md` at `part1/README.md`. The book configuration and the chapter below are **proposed inputs** for the first increment.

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

```mathscribe,equation
calculation = "ideal"
expression = "interval"
```

Here is how the author asked for that equation.

````markdown
```mathscribe,equation
calculation = "ideal"
expression = "interval"
```
````
`````

Call the executable directly with `supports html`, an unknown renderer, a valid recorded request, malformed input and a failing book. A supported probe exits zero. An unsupported probe exits nonzero. Reserve stdout for the single serialised transformed Book on success. Errors go to stderr with nonzero exit and no partial book. Enable EPUB only when it has a working route. Then run `mdbook build`. Check `part1/index.html` for **one** live MathML equation, base 2, the quotient `(n + 1) / n`, one literal inner fence and no duplicated transformation. Include another chapter and a draft to exercise traversal before adding C2.

## Author contract

**Decided with Duncan.** Write native Mathscribe TOML at the point of discovery. Publish a view with a comma-qualified fence or insert a single value with `#ms`. Moving a definition into a shared file keeps its `id` and all references intact. No imports, aliases, active calculation, secondary language or per-use file paths are needed. The earlier sketch has no compatibility obligation. The MATLAB/Octave adaptor is separate future work in Mathscribe’s backlog.

### Where a calculation is visible

**A definition belongs to its directory and is visible there and in every descendant directory.** This applies equally to an embedded definition and an external file. Use the physical source hierarchy, independent of `SUMMARY.md` order, narrative order, chapter numbering and rendered URLs. A definition may follow its first use or live in a later sibling Markdown file in the same directory.

| Where the author defines `harmonics` | Where the author can use it |
|---|---|
| Inside `src/part1/chapter65/01-overtones.md` | Every page in `chapter65/` and below, including `02-partials.md` |
| Extracted to `src/part1/chapter65/maths/harmonics.toml` | Exactly the same pages under the proposed file convention |
| Moved to `src/part1/maths/harmonics.toml` | Every page in Part I and its subdirectories |
| Moved to `src/maths/harmonics.toml` | The whole book, including Part II |

These are successive locations for one definition. **Never shadow implicitly.** Two definitions with the same ID in the same scope or on one ancestor chain are an error, even when their contents agree. Identify both locations and the conflicting scope. The same ID in disjoint branches is legal. Siblings cannot see across branches. Moving a definition upward can expose a conflict in a previously independent subtree. Check it before rendering.

**File discovery proposal.** For the examples, a `maths/` folder holds the external TOML documents for its parent directory. Scan direct TOML children of that designated folder at each source level. A possible `directory = "calculations"` setting under `[preprocessor.mathscribe]` changes the convention book-wide. Decide at arc opening whether to use that convention, adjacent `*.mathscribe.toml` files, or both. Never infer identity from the filename or scan unrelated TOML as calculations. Embedded definitions come from actual book chapters. A private data root must not introduce a second visibility rule.

### Six fences

Use `mathscribe,OPERATION` in lowercase with kebab-case names and no spaces around the comma. All bodies are TOML. A definition is an ordinary schema 1 document, with no plugin keys. This example uses the Chapter 65 data beside the chapter in `data/c2.json`.

````markdown
```mathscribe,define
schema = 1
id = "harmonics"

[data]
source = "data/c2.json"
records = "series"
order-by = "partial"
step = 1

[parameters]
threshold = 100

[symbols]
partial = "n"
frequency_hz = "f"
"midi.number" = "m"
threshold = "τ"
interval = "I"

[derive.interval]
expression = "1200 * log2(next(frequency_hz) / frequency_hz)"
description = "Interval to the next partial"
unit = "cents"

[select.first-below]
first = "interval < threshold"
symbol = "n_s"

[select.first-repeated-key]
first = "midi.number == next(midi.number)"
symbol = "n_r"
```
````

Extract the body verbatim except for any relative data paths that need rebasing. For example, in `chapter65/maths/harmonics.toml` use `source = "../data/c2.json"` to keep the same input. Remove the original definition when extracting. Check the input digest and all published values after the move. The logical source location changes.

The five display fences take `calculation = "harmonics"` by ID. The header selects the operation. A second `display` key is invalid.

| Header | Additional body keys | Published meaning |
|---|---|---|
| `mathscribe,define` | Native document including `id` | Registers the calculation and emits nothing |
| `mathscribe,equation` | `expression` | `Publication::equation` for a derived column. No row or precision |
| `mathscribe,worked-example` | `expression`, `at`, optional `precision` | Work an integer coordinate or the first coordinate of a named selection |
| `mathscribe,selection` | `selection` | Show the predicate and first match or the explicit empty statement |
| `mathscribe,table` | `caption`, ordered nonempty `columns`, optional inclusive `range = [lo, hi]` and `precision` | Use `coordinate`, `field:PATH` and `column:NAME` for `TableColumn`. A real field called coordinate is `field:coordinate` |
| `mathscribe,provenance` | No further required keys | Compact source note with ID, schema, software, effective parameters, input kind, digest and display precision. Hide absolute paths |

Reject missing commas, missing or unknown operations, duplicate or unknown keys, invalid combinations, fractional coordinates and out-of-range precision. Suggest a correction at the header or offending key. A display may select a declared variant under the [comparison proposal](#a-comparison-without-duplicating-a-document). Keep the table’s `column:` vocabulary distinct from the inline `result:`. See the [worked passage](project-plan.md#the-page-we-want-to-write).

### Inline references

**Option E with `#ms`.** Each directive names its document explicitly. After the optional `::` anchor, a single space-separated selector names the kind of value. A single colon introduces its operand. Dots inside `field:` and `next:` belong to the input path. An equals sign binds an option.

```text
{{#ms DOCUMENT param:NAME [OPTIONS]}}
{{#ms DOCUMENT::SELECTION SELECTOR [OPTIONS]}}
{{#ms DOCUMENT::COORDINATE SELECTOR [OPTIONS]}}
```

Brackets in the grammar denote optional material. Apply core identifier rules. A named selection starts with a letter and anchors its first hit. A decimal integer anchors the actual ordering key, independent of the selection, viewport and original row position. The selector is mandatory. Never guess a field from a column name or silently substitute a different row.

| Reference | Mathscribe 0.1 value | Reader sees |
|---|---|---|
| `{{#ms harmonics param:threshold precision=0}}` | `Parameter` | 100 |
| `{{#ms harmonics::first-below coordinate}}` | `SelectedCoordinate` | 17 |
| `{{#ms harmonics::first-below field:partial}}` | `SelectedField`, current | 17 |
| `{{#ms harmonics::first-below next:partial}}` | `SelectedField`, next ordered row | 18 |
| `{{#ms harmonics::first-below result:interval}}` | `SelectedColumn` | 98.95 cents |
| `{{#ms harmonics::first-repeated-key field:midi.name}}` | `SelectedField`, nested path | F♯6 |
| `{{#ms harmonics::22 coordinate}}` | `Coordinate` | 22 |
| `{{#ms harmonics::22 field:midi.number}}` | `Field` | 90 |
| `{{#ms harmonics::17 result:interval}}` | `Column` | 98.95 cents |

Use `publication().resolve(...)`. The coordinate is the ordering key even if its field has a different name. `next:` reads an input field relative to a named selection. Core 0.1 has no fixed-coordinate successor operation. Reject `::17 next:partial` and a missing successor. Test 2 → 5 on irregular input. Never add one to manufacture a successor.

Recognise one complete directive in an eligible span. Allow whitespace-separated `precision=0..15` and proposed `variant=NAME` at most once each. Reject unknown options and trailing tokens. Keep numbers, text and integers typed through resolution. Precision affects presentation only. The default binary64 presentation is two decimal places. `precision=6` on the selected interval produces 98.954592 cents. Render the cell unit once. The author supplies “cents” for the unlabelled threshold. Escape text for the final Markdown and HTML or XHTML contexts without double escaping or reinterpreting output as directives.

For each mathematical display offer native MathML with optional companion LaTeX source from the same `PublishedMath`. Preserve the actual substitution, grouping and approximation sign. Never parse the displayed formula to recover a value.

### A comparison without duplicating a document

Proposed book-level variants hold named scalar overrides only. They do not declare calculations. Reject unknown, nonnumeric or nonfinite overrides, unknown variants and duplicate bindings. An unused variant has no effect.

```toml
[preprocessor.mathscribe.variants.narrow]
threshold = 90
```

````markdown
At {{#ms harmonics param:threshold precision=0 variant=narrow}}
cents, the answer moves to partial
{{#ms harmonics::first-below coordinate variant=narrow}}.

```mathscribe,worked-example
calculation = "harmonics"
expression = "interval"
at = "first-below"
variant = "narrow"
precision = 2
```

```mathscribe,selection
calculation = "harmonics"
selection = "first-repeated-key"
```
````

Every variant starts from the base capture. Two consecutive references with different variants must never inherit one another’s overrides. The independent edit test still changes the actual TOML, rebuilds in a new process, and compares that result to the earlier replay.

### Literal text and empty results

Transform only eligible author requests. Work against original source offsets from a Markdown parser compatible with the chosen mdBook version. Collect non-overlapping spans once, splice unchanged bytes around them and never scan generated output. Check tabs, Unicode before a directive, CRLF, adjacent directives and outer longer fences. Ignore inline code, indented code, other languages, literal nested examples, escaped openers, link targets and raw HTML. Test inline HTML text between paired tags separately. Preserve unsupported containers or reject live syntax there with a located error. Document the choice. Start with prose paragraphs and standalone blocks. Add admonitions only through a tested ordering route.

An existing selection with no hits is a legitimate mathematical result. A selection display explains absence. A sentence requesting a specific missing match or a worked example anchored to it fails with `NoMatch` and a suggestion to use a selection display. Unknown names and invalid arithmetic are distinct errors. Empty tables preserve headings and explicitly report the empty range. Do not invent a zero, drop a failing operand or promote a later visible match.

## Author CLI and diagnostics

**Design direction.** An author should be able to trace a published number to the passage that requested it, the definition in scope, its inputs and the actual arithmetic. The following commands and output are proposals for the same `mdbook-mathscribe` binary. They are examples for design and testing, with no implementation claim.

Run from the book root. Use the same configuration, chapter traversal, scope index, selectors, evaluation and formatting as the preprocessor. Keep the no-argument mdBook protocol and `supports RENDERER` separate from human-readable output. The CLI should work offline without publishing a book. Document any difference between on-disk locations and the input after earlier preprocessors. Fail clearly when the same source context cannot be reproduced.

```sh
mdbook-mathscribe check
mdbook-mathscribe list
mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/chapter65/02-partials.md
mdbook-mathscribe references harmonics
```

| Command | Author’s question | Proposed behaviour |
|---|---|---|
| `check` | Will my maths resolve? | Validate all definitions including unused ones, data, requests, selectors and options without rendering. Exit nonzero on errors. Distinguish an empty selection from a request for its missing value. |
| `list` | What have I defined, and where? | List each ID, effective scope, source kind and book-relative path with line for embedded definitions. Show disjoint definitions separately. |
| `explain` | Why did this number appear? | Accept the exact contents after `#ms` in quotes. Resolve in the named chapter, including any precision or variant. Show the definition, input identity, effective parameters, selected coordinate, operands, raw outcome and published form as applicable. |
| `references` | What would change if I edited this calculation? | List real inline and display uses grouped by resolved definition, with chapter, line and operation. Exclude declarations and literal examples. Allow `--from` to select one visible definition when an ID occurs in disjoint scopes. |

For example, the explanation of the interval in the [opening passage](project-plan.md#the-page-we-want-to-write) should make the following facts visible. This abbreviated sketch uses the input-backed C2 document.

```text
Definition       src/part1/chapter65/01-overtones.md (harmonics)
Input            src/part1/chapter65/data/c2.json
Selection        first-below    interval < threshold
Threshold        100
Partial          17 → 18
Frequencies      1111.908652527544 Hz → 1177.3150438526939 Hz
Expression       1200 * log2(next(frequency_hz) / frequency_hz)
Raw interval     98.95459223036794 cents
Published        98.95 cents
```

Show the actual two frequencies and unrounded interval when available. Substituting the ideal ratio 18/17 would hide which observations were used. Compare with the fixed `harmonics::17 result:interval` after changing the threshold. The selected output moves, the fixed one stays put. Reconcile both with the built page. A reference inventory can later help map recurring mathematical ideas in Part I to their treatment in Part II.

### Errors authors can act on

- For an unknown calculation, identify the reference and offer a nearby visible ID and its definition. For a misspelled operation or selector, show a corrected spelling before attempting evaluation.
- For conflicting IDs, report **both** definitions and the affected directory. Never select the nearest definition. Test embedded against embedded, embedded against file, and file against file.
- For a failed expression, connect the use to its defining TOML, with the relevant coordinate, input field, operands and provider cause where available. For example, a logarithm of zero at partial 1 should lead back to the expression. Preserve the distinction between known source spans and inferred context.
- Prefer book-relative paths with line and column. Keep unrelated payloads and absolute paths private. Check stderr and exit status on failure and stable ordering of lists on repeated runs. An editor should be able to fix the problem without reading a Rust stack trace.

## Implementation boundaries

**Two passes.** First collect the original spans of requests and definitions across the entire book, discover files, parse the definitions and check for scope conflicts. Then resolve all requests against that index, evaluate, publish and remove definition spans. A forward reference works in one file and across files regardless of traversal order. Reversing chapter order must not change the results. Preserve literal examples in both passes.

1. **Book traversal.** Retain the context and process all nested chapters. Resolve a chapter against `ctx.root`, the configured book source directory and `Chapter::source_path`. Drafts without a path and without requests pass through. Reject a request with no defensible base. For content already expanded by links, document that paths resolve from the containing chapter’s source directory. Report positions in the input actually received. Preserve all unrelated chapter metadata, nesting and names.
2. **Resolution.** The basic public demo stores inputs under the source root. Resolve the calculation ID in the requesting chapter’s scope. Resolve data relative to the defining Markdown file or external TOML file using `DataRequest::resolved_path()`, even when a descendant makes the request. If a separate root is configured, enforce its boundary for the inputs it governs. Canonicalise and check component containment at both hops, including symlinks. Allow a safe `../data` from a nested directory. Reject absolute paths, network locations, missing files and escapes. Apply bounded reads to regular files. The core limits TOML to 65,536 bytes and JSON to 1 MiB. Do not expose unrelated paths or payloads through errors or provenance.
3. **Evaluation.** Give `Document::parse` a stable book-relative location and the exact TOML. For embedded definitions keep the chapter’s parent as the base for data paths, and track ID and original span separately to distinguish multiple definitions in one file. Use `evaluate_generated` for a finite domain or `evaluate` with a host `DataResolver` returning the correct `InputSource` bytes, logical ID, version and schema. Distinguish publication labels from validation. Preserve the original data order in origins even after the core sorts rows. A change to external bytes requires a new evaluation. Calling `replay` on the old capture cannot reread them.
4. **Reuse.** Within one invocation capture each logical dependency once. Cache a base by logical location, actual document and input identity, generation spec where applicable and host labels. Equal document IDs in disjoint scopes must remain independent. Use sorted override names with their finite binary64 bits for variants. Use `replay` once per distinct effective override set and `with_display_settings` for each precision. Reuse a view only with matching settings. The public run ID includes location and display precision. A different ID need not indicate new arithmetic. Test counters at resolver, evaluator and replay boundaries. No cross-process registry or persistent cache in Project 01.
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

The initial five-chapter rehearsal omits the appendix. A historical draft using the earlier syntax uses 15 live blocks and 18 inline references plus literal controls. Its TOML and named references were checked against the fixtures. These counts describe the draft, not an additional acceptance requirement. Recreate the specimen with the agreed syntax before using it as a test. The actual plugin fixture should be versioned in the source repository with each new capability. Use a machine-checked build to compare the edited and original outputs. It is fine for authored prose, CSS and equations to be arranged differently across editions as long as they convey the same quantities.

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
2. Run the real book from an independent consuming directory with a fixed external-file tree. Verify DOM and XHTML by chapter and coordinate. Use the public API and an independent logarithmic-ratio oracle. Compare all 33 input rows and all 32 adjacent intervals, including the first hit.
3. Change only the default threshold from 100 to 90. Record a document digest change, equal input digest, moved prose, selection, substitution and optional figure annotation. The general rule, all raw values, interval values, the 16–19 table and equal-key result stay fixed. A replay and an edited source have different provenance even where they display the same number.
4. Rebuild after editing only a referenced data file. Repeat with a fresh directory and compare semantic results. Keep automatic serving or file-watching claims separate until the chosen host really detects that change.
5. Repeat with an installed archive, the same local inputs and no network access. Check generated ZIP members, manifests, alternatives, chapter links and a named reading system. Test the real sibling alone, this plugin alone, then both orders. A pass-through stand-in can test preservation early but cannot close the joint criterion.
6. Move the embedded definition into its directory’s shared folder, then up to the book scope. Rebase data paths, keep all references byte-identical and compare the input and published results. Check a disjoint duplicate, a conflicting promotion, a forward reference, multiple IDs in one page and literal examples. Compare CLI diagnostics, inventory, traces and use sites with the actual preprocessor run.
