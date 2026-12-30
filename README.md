# mdbook-mathscribe

Publish Mathscribe calculations in offline mdBook HTML and EPUB editions.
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
