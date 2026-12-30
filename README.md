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

## Install and build from the package

With Rust 1.95.0 and the locked registry dependencies cached, package and
install from the extracted archive. Run from the repository root. These
commands create a private temporary installation and consumer.

```sh
ROOT=$(pwd)
WORK=$(mktemp -d)
cargo +1.95.0 package --offline --locked --target-dir "$WORK/target"
mkdir "$WORK/unpacked"
tar -xzf "$WORK/target/package/mdbook-mathscribe-0.1.0.crate" -C "$WORK/unpacked"
PACKAGE="$WORK/unpacked/mdbook-mathscribe-0.1.0"
cargo +1.95.0 install --offline --locked --path "$PACKAGE" --root "$WORK/install"
export PATH="$WORK/install/bin:$PATH"
cp -R "$PACKAGE/examples/between-the-harmonics" "$WORK/book"
(cd "$WORK/book" && mdbook-mathscribe check && mdbook-mathscribe list)
mdbook build "$WORK/book"
mdbook-mathscribe finish-epub \
  "$WORK/book/book/epub/Between the harmonics.epub" "$WORK/finished.epub"
```

The standalone book supports HTML and EPUB. See the edition commands below
for the rendered paths. The renderer and host must already be installed.

## Stage the paired HTML example

Python 3 and a compatible mdbook-plotters binary are required for this
optional staging route. Plotters is tested at source revision
`86db201c8dedf670dd8c0c7b634421659ae1e2f6`. Supply your tested binary
and mdBook 0.5.4. Choose a new output directory outside the package source tree.
The script copies the packaged book into that directory,
moves the harmonics definition to a shared file and builds it. Run either
order with a distinct output path.

```sh
python3 "$PACKAGE/scripts/stage-paired-example.py" \
  --mathscribe "$WORK/install/bin/mdbook-mathscribe" \
  --plotters /path/to/mdbook-plotters --mdbook /path/to/mdbook \
  --output "$WORK/paired" --order mathscribe-first
```

Use `--order plotters-first` for the other order. Open
`$WORK/paired/book/index.html`. Only the staged copy permits Plotters
source writes. Downloadable projections expose the plotted values. The paired
book is HTML-only because Plotters does not support EPUB. The standalone
Mathscribe plugin has no Plotters dependency.

With Plotters before Mathscribe, author CLI commands reject the earlier
external preprocessor because they cannot reproduce its changes safely.
Use the Mathscribe-first order for check, list, explain and references.
Both orders build the actual book. Failed staging retains its new directory
for inspection. Choose a new output path for another attempt.

## Build offline editions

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
