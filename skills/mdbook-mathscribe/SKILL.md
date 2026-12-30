---
name: mdbook-mathscribe
description: Publish generated and external Mathscribe views and inline values in mdBook HTML.
---

# mdbook-mathscribe

| Task | Guide |
| --- | --- |
| Install, configure and build a first book | [First book](../../docs/guides/01-first-book.md) |
| Insert values, publish views and compare thresholds | [Writing a chapter](../../docs/guides/02-writing-a-chapter.md) |
| Extract, promote and protect calculation inputs | [Share calculations](../../docs/guides/03-sharing-calculations.md) |
| Check, trace and find uses of calculations | [Checking a book](../../docs/guides/04-checking-a-book.md) |

Use mdBook 0.5.4 and HTML. Define native TOML in a
`mathscribe,define` fence or directly in a `maths/` directory. Its parent
scope applies to descendants. Use `mathscribe,equation` fences with
`calculation` and `expression` string options. Use `mathscribe,worked-example` with `calculation`, `expression` and `at` (integer or selection name). Use `mathscribe,selection` with `calculation` and `selection`. Use `mathscribe,table` with `calculation`, `caption` and ordered `columns`, optionally `range` and `precision`. Use `mathscribe,provenance` with `calculation` and optional `precision`. All views accept `variant`. Equation, worked-example and selection accept `latex = true`. Keep live fences outside lists
and quotes. Use a longer outer fence for literal examples.

Use `{{#ms DOCUMENT param:NAME}}` for parameters and explicit anchors
with `coordinate`, `field:PATH`, `next:PATH` or `result:NAME` for values.
Set `precision=0..15` or `variant=NAME` once per reference. Named variants
replay from the base capture. Keep live prose references outside lists and
quotes.

Run `mdbook build`, inspect the rendered values and check stderr for
source locations. Verify moved definitions against their rebased data paths.

From the book root run `mdbook-mathscribe check`, `list`, `explain` with an
exact reference body and `--from` chapter, or `references ID` to find uses.
The CLI supports HTML 0.5.4 and rejects unsupported earlier preprocessors and
file-including links helpers. Check evaluates unused definitions as well.

For captured-input edits and repair, follow the checking guide. The example
book's evidence appendix links the separately runnable Rust companion.
