# mdbook-mathscribe

An HTML preprocessor for publishing Mathscribe calculations in mdBook 0.5.4.

Start with [your first book](docs/guides/01-first-book.md), then
[write a chapter](docs/guides/02-writing-a-chapter.md) and
[share and move calculations](docs/guides/03-sharing-calculations.md), then
[check a book](docs/guides/04-checking-a-book.md). The
[wayfinding skill](skills/mdbook-mathscribe/SKILL.md) links the author workflow.
The [example book](examples/between-the-harmonics/book.toml) demonstrates a
generated equation, an external C2 calculation, population and irregular examples,
a literal teaching listing and an evidence appendix.

HTML supports definitions, equations, worked examples, selections, semantic
tables, provenance and typed inline values with named parameter comparisons.
Mathematical views optionally disclose copyable LaTeX. The author CLI checks,
lists, explains and inventories calculations from the book root. EPUB remains
outside the supported editions.

The [Rust companion](examples/between-the-harmonics/src/companion.rs) exercises
scalar records, tied reductions and document selection means separately from
the author syntax. Run it with `cargo +1.95.0 run --offline --locked --example harmonics-companion`.
