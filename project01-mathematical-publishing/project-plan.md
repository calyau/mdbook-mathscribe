# Publishing mathematical explanations in mdBook

**Project 01 · v1.1 · Proposed for review · 30 December 2026**

| Field | Value |
|---|---|
| project | `project01-mathematical-publishing` |
| status | Planned. No active arc, issued assignment or accepted implementation. |
| depends-on | Mathscribe 0.1.0, an mdBook host and, for EPUB, a tested renderer and reader. See [compatibility](design.md#compatibility-and-distribution). |
| blocks | The first documented, independently reproducible mathematical publishing workflow for OTH |
| related | calyau/mathscribe Project 01, calyau/mdbook-plotters Project 01, music-comp/mdbook-fermata, cnbb/open-tone-harmony Chapter 65 |
| source | `calyau/mdbook-mathscribe` main `5bacc9cbe7d8ae73c3539d99c91197bdf8100143`. Original planning sketch `823038e19f1fd3fd7e9963584c565c22bbb99904`. |

## The page we want to write

An author asks when consecutive partials first come within a semitone. Another chapter asks when consecutive partials first round to the same piano key. Let readers skip a derivation or follow it all the way from a sentence to the two frequencies that produced the result. The book author owns the interpretation.

Here is a complete proposed passage for a chapter beside `calculations/`. [Authoring and implementation design](design.md) defines the notation and gives the other views. The spelling is a proposal for this plugin. These are not existing Mathscribe commands.

````markdown
The first interval below {{#mathscribe calculations/harmonics.toml param:threshold}} cents
begins at partial {{#mathscribe calculations/harmonics.toml first:first-below}}.
The pair spans {{#mathscribe calculations/harmonics.toml result:first-below:interval}}.

```mathscribe
calculation = "calculations/harmonics.toml"
expression = "interval"
display = "equation"
```

```mathscribe
calculation = "calculations/harmonics.toml"
expression = "interval"
display = "worked-example"
at = "first-below"
precision = 2
```

```mathscribe
calculation = "calculations/harmonics.toml"
display = "table"
caption = "Intervals between neighbouring partials"
columns = ["coordinate", "field:midi.name", "column:interval"]
range = [16, 19]
precision = 2
```
````

A single edit in the authored TOML moves the answer from 17–18 at 98.95 cents to 19–20 at 88.80 cents. Both table versions have the same values. The first repeated key remains 22–23 at F♯6, MIDI 90. This is the acceptance demonstration even if we also allow named comparisons within a page.

## Definition of done

A second author installs a packaged Rust preprocessor, follows its guide and builds the same source book offline in HTML and EPUB with prerequisites cached. Prose, symbolic rules, worked substitutions, first-match statements and accessible tables agree with the same Mathscribe evaluations. The book includes generated and external data, an unrelated subject, literal examples and a reproducible change. Diagnostics explain where to fix bad input. A clean rebuild cannot silently retain an old result. A real reader can reach the mathematical content in each advertised edition.

The [project ledger](ledger.md) preserves the five founding obligations, including the real sibling integration test, and adds the checks exposed by reviewing the finished library. Only independent project reproduction and Duncan’s decision close the project. Release and registry publication are separate.

## Findings from the review

| The sketch assumed or left open | What changes in the proposed design |
|---|---|
| A core file reader | Mathscribe accepts text and a host resolver. The plugin owns the book root, path policy, bytes, labels and diagnostics. |
| A dotted name identifies a selection and a field | A raw path such as `midi.name` already contains a dot. Use typed selectors for parameters, the selected coordinate, current or next fields and derived results. No legacy parser is required for an unshipped sketch. |
| A shared run for a whole build | mdBook invokes a preprocessor per renderer. Share captures inside an invocation. Compare equivalent runs across processes using stable logical paths, inputs and effective settings. |
| An equation and worked result cover the library | Publish the selection rule itself. Exercise replay, explicit emptiness, precision, provenance, hidden successors, generated domains, tied values and independent applications. See [book exercises](design.md#the-exercise-book). |
| Renderer success proves a usable edition | Inspect the actual HTML, EPUB package, local links, mathematical markup and reading experience. See the [rehearsal](design.md#what-was-rehearsed). |
| The figure plugin is ready | Its main branch at `90e6077` contains a starter repository. Standalone work can start immediately. The original paired P4 check remains open until a real compatible sibling can run, or Duncan explicitly revises that criterion. |

## Roadmap

| Arc | Usable outcome and destination | Actual inputs and exit evidence |
|---|---|---|
| **01 · One equation in a real book** | A Rust binary, documented `book.toml` entry and nested HTML sample in the source checkout. Run one generated equation first, then load the C2 JSON through the host resolver. | Start with the pinned local core, mdBook 0.5.4 and a new source branch from clean main. Prove both paths with the actual subprocess. Test renderer negotiation, code boundaries, nested README, containment, literal preservation and located failures. |
| **02 · One calculation, many readings** | Add typed inline references, numerical and selected worked rows, selection statements, tables, comparisons, explanations of provenance and the HTML exercise book. Keep source examples and author guides alongside the binary. | Requires Arc 01’s positions, resolver and route to HTML. Rebuild after the real edit, replay and data changes. Compare semantics, markup, cache counts and a signed-off first-use example. Check every exercise in the [coverage map](design.md#the-exercise-book). |
| **03 · Offline editions and distribution** | Package the plugin, reproducible example book, edition styles, author guide, renderer matrix and evidence for an independent consumer. Exercise both preprocessors together. | Requires an accepted HTML workflow. Test actual EPUB output and a text alternative, a real reading system, changed data, nested paths, offline rebuild and install from the archive. The real sibling is a prerequisite for the joint test only. |

**First usable increment.** From a fresh book build one equation for the generated `ideal.toml` in `src/part1/README.md`. Keep a literal copy in a four-backtick teaching example. Verify that the real HTML shows one typeset equation and one intact code listing. This isolates the preprocessor contract before file-backed data or more syntax enters the picture. The [opening checks](design.md#opening-checks) provide the starting fixture.

## Boundaries and decisions

- Mathscribe owns parser, arithmetic, data validation, selection, precision, notation and operand origins. This plugin owns Markdown, host resolution, author diagnostics, edition rendering and accessibility. Plots belong to the [sibling project](https://github.com/calyau/mdbook-plotters). Both read the shared external calculation independently in either order.
- No second expression language, arbitrary Rust execution in the plugin, shell directives, implicit filesystem access, remote math service or chart engine. No new music policy or changes to OTH or the library. The sensor reduction example is a Rust companion exercise. A declarative reduction syntax would need its own design.
- External calculations are sufficient for cross-chapter sharing. A chapter-local definition such as `display = "none"` with an `@harmonics` reference still needs a namespace, lifetime and process-boundary decision. No such alias is assumed here.
- Recommended decisions before implementation are mdBook 0.5.4 as the first tested host, typed references, and a comparison variant scoped to a single reference or fence. The design proposes an EPUB fallback and identifies the outstanding renderer issue. Adopt or revise these explicitly at arc opening.

## Workflow and authority

Duncan requested a planning review and preparation for exercising the completed library in a book. Sofie (CDC) reviewed the draft, reconciled the API and assembled a disposable rendering rehearsal. The two-contributor workflow remains the default. CDC prepares plans and independently reviews CC’s implementation. Duncan relays assignments and retains scope, integration, release and final acceptance decisions. No implementer is assigned by this revision. When the design and first arc are agreed, open the arc plan, ledger and first slice in this planning worktree. Keep executable deliverables and user docs in source, preserve issued prompts and record independent checks in `cdc-verification.md`. Require fresh composition evidence at arc and project scale. Keep disputed changes open for Duncan. The rehearsal does not close a row or authorise an implementation run.

## Version History

- v1.0 · 2026-12-29 · Initial roadmap from the OTH authoring experiments. See the [project ledger](ledger.md).
- v1.1 · 2026-12-30 · Reviewed the original vision against Mathscribe 0.1.0 and real mdBook builds. Replaced the assumed core reader and untyped shorthand in the proposal, specified the three arcs’ inputs and exits, retained the sibling requirement and added measurable coverage. No implementation or acceptance status changed.
