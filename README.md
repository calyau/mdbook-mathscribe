# mdbook-mathscribe

An HTML and EPUB preprocessor for publishing Mathscribe calculations in mdBook 0.5.4.

Start with [your first book](docs/guides/01-first-book.md), then
[write a chapter](docs/guides/02-writing-a-chapter.md) and
[share and move calculations](docs/guides/03-sharing-calculations.md), then
[check a book](docs/guides/04-checking-a-book.md). The
[wayfinding skill](skills/mdbook-mathscribe/SKILL.md) links the author workflow.
The [example book](examples/between-the-harmonics/book.toml) demonstrates a
generated equation, an external C2 calculation, population and irregular examples,
a literal teaching listing and an evidence appendix.

Both editions support definitions, equations, worked examples, selections, semantic
tables, provenance and typed inline values with named parameter comparisons.
Mathematical views optionally disclose copyable LaTeX. The author CLI checks,
lists, explains and inventories calculations from the book root.

The [Rust companion](examples/between-the-harmonics/src/companion.rs) exercises
scalar records, tied reductions and document selection means separately from
the author syntax. Run it with `cargo +1.95.0 run --offline --locked --example harmonics-companion`.

## Build offline editions

Use mdBook 0.5.4 and mdbook-epub 0.5.4. The plugin uses Rust 1.95.0.
Install the renderer separately with a toolchain it supports. Its published
manifest requires Rust 1.96. The commands below assume both renderer binaries
are already on PATH and the locked dependencies are cached.

| Edition | Route | Reading |
|---|---|---|
| HTML | mdBook HTML output | Native MathML, focusable scrolling, semantic tables |
| EPUB 3 | mdBook EPUB output followed by finish-epub | Native MathML and a labelled visible structural reading |
| Other renderers | Unsupported | Negotiation rejects them |

From the repository root, run the following in a shell. The temporary
installation and copied book leave the checkout untouched.

```sh
ROOT=$(pwd)
WORK=$(mktemp -d)
cargo +1.95.0 install --offline --locked --path "$ROOT" --root "$WORK/install"
export PATH="$WORK/install/bin:$PATH"
mdbook --version
mdbook-epub --version
cp -R "$ROOT/examples/between-the-harmonics" "$WORK/book"
mdbook build "$WORK/book"
mdbook-mathscribe finish-epub \
  "$WORK/book/book/epub/Between the harmonics.epub" "$WORK/finished.epub"
```

Open `$WORK/book/book/html/index.html` and `$WORK/finished.epub`. The
renderer produces the raw archive under `book/epub`. Finishing creates a
new file and refuses to overwrite an existing path. It repairs the pinned
renderer's metadata and MathML declarations with bounded structural checks.
Run EPUBCheck 5.4.0 on the finished archive for independent conformance
evidence. The finishing command does not perform full EPUB schema validation. The raw renderer
archive requires finishing before distribution.

The companion chapter provides a copyable Rust listing in both editions.
The executable source also ships at
`examples/between-the-harmonics/src/companion.rs`. The test suite checks
that the listing matches it. The example uses local CSS and native MathML
without a network typesetter. EPUB readers may display MathML differently,
so the visible reading supplies the notation and complete coordinate domain.
The optional LaTeX disclosure remains source code. Arbitrary renderers and
third-party preprocessors are outside this edition matrix.
