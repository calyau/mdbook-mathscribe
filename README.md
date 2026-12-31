# mdbook-mathscribe

Write a calculation once in [Mathscribe](https://github.com/calyau/mathscribe).
Use its results in prose, equations, worked examples and tables throughout
an offline mdBook. Rebuild to update the HTML and EPUB editions together.

## How the answer is chosen

The interval between harmonics 17 and 18 rounds to **98.95 cents**.
Why does a search for the first interval below **98.953 cents** skip it?

![The mdBook chapter “How the answer is chosen” shows the interval formula, substitutes the two frequencies and finds 98.954592 cents. The first interval below the cutoff starts at harmonic 18.](docs/images/how-the-answer-is-chosen.png)

Mathscribe compares the interval before rounding it for display.
The [chapter](examples/between-the-harmonics/src/part1/precision.md) uses
these two fences to show the general equation and work through harmonic 17.
Both draw on the same [calculation](examples/between-the-harmonics/src/part1/definition.md)
as the numbers in the prose.

~~~~markdown
```mathscribe,equation
calculation = "harmonics"
expression = "interval"
latex = true
```

```mathscribe,worked-example
calculation = "harmonics"
expression = "interval"
at = 17
precision = 6
latex = true
```
~~~~

## Start writing

Start with [your first book](docs/guides/01-first-book.md), then
[write a chapter](docs/guides/02-writing-a-chapter.md),
[share calculations](docs/guides/03-sharing-calculations.md),
[check a book](docs/guides/04-checking-a-book.md), and
[publish editions and paired books](docs/guides/05-publishing-and-sharing.md).
The [author skill](skills/mdbook-mathscribe/SKILL.md) routes these tasks.

The [Between the harmonics](examples/between-the-harmonics/book.toml) example
uses generated and external data, typed inline values, equations, worked
examples, selections, tables and provenance. Its [Rust companion](examples/between-the-harmonics/src/companion.rs)
exercises the public calculation APIs separately.

## Build and publish

Use mdBook and mdbook-epub 0.5.4 with the plugin built on Rust 1.95.0.
The EPUB renderer requires Rust 1.96 to build. The publishing guide covers
private archive installation, explicit EPUB finishing, independent validation
and optional HTML pairing. HTML presents native MathML with focusable scrolling.
EPUB 3 includes native MathML and a visible structural reading. Other renderers
are unsupported.

From the source root, run the companion with
`cargo +1.95.0 run --offline --locked --example harmonics-companion`.
