# mdbook-mathscribe

Write a calculation once in [Mathscribe](https://github.com/calyau/mathscribe).
Use its results in prose, equations, worked examples and tables throughout
an offline mdBook. Rebuild to update the HTML and EPUB editions together.

## How the answer is chosen

The interval between harmonics 17 and 18 rounds to **98.95 cents**.
Why does a search for the first interval below **98.953 cents** skip it?

Here’s the complete [chapter](examples/between-the-harmonics/src/part1/precision.md)
from *Between the harmonics*. It uses the book’s shared
[`harmonics` calculation](examples/between-the-harmonics/src/part1/definition.md)
and the [`precise` cutoff in `book.toml`](examples/between-the-harmonics/book.toml).

~~~~markdown
# How the answer is chosen

The interval at 17 prints as {{#ms harmonics::17 result:interval}}. Why does
a cutoff of {{#ms harmonics param:threshold precision=3 variant=precise}} cents
reject it? The value to six places is
{{#ms harmonics::17 result:interval precision=6}}, above that cutoff.
The predicate compares the captured numbers before rounding.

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

At the precise cutoff the first match is
{{#ms harmonics::first-below coordinate precision=0 variant=precise}},
{{#ms harmonics::first-below coordinate precision=2 variant=precise}},
{{#ms harmonics::first-below coordinate precision=6 variant=precise}} and
{{#ms harmonics::first-below coordinate precision=15 variant=precise}} at
display precisions 0, 2, 6 and 15 respectively.

```mathscribe,selection
calculation = "harmonics"
selection = "first-below"
variant = "precise"
latex = true
```

```mathscribe,provenance
calculation = "harmonics"
variant = "precise"
precision = 6
```
~~~~

![The mdBook chapter “How the answer is chosen” shows the interval formula, substitutes the two frequencies and finds 98.954592 cents. The first interval below the cutoff starts at harmonic 18.](docs/images/how-the-answer-is-chosen.png)

Mathscribe compares the interval before rounding it for display. The value
at harmonic 17 is about 98.954592 cents, just above the cutoff. The first
match starts at harmonic 18, however many decimal places you display.

## Try the example

From the repository root, use Rust 1.95 or later with mdBook 0.5.4 and
mdbook-epub 0.5.4 on your PATH. The example builds both editions.

```sh
cargo install --locked --path .
mdbook build examples/between-the-harmonics
```

Open `examples/between-the-harmonics/book/html/part1/precision.html` and
select the Navy theme to see the page above. The
[publishing guide](docs/guides/05-publishing-and-sharing.md) explains
how to finish and validate the EPUB.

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
