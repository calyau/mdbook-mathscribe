# Build your first mathematical book

Start in the mdbook-mathscribe source root. The plugin requires Rust 1.95.0
and cached locked dependencies for the offline command. For a connected first
install, omit `--offline`. Install mdBook 0.5.4 and mdbook-epub 0.5.4 in a
private tools directory and put both binaries on PATH first. The host can be
built with Rust 1.95.0. The EPUB renderer requires Rust 1.96 or newer to build.
Use a compatible prebuilt 0.5.4 renderer if that toolchain is unavailable.
The commands use those installed tools and install the plugin in a fresh root.

```sh
ROOT=$PWD
work=$(mktemp -d)
mdbook --version
mdbook-epub --version
cargo +1.95.0 install --path "$ROOT" --locked --offline --root "$work/install"
export PATH="$work/install/bin:$PATH"
mdbook-mathscribe --version
cp -R "$ROOT/examples/between-the-harmonics" "$work/book"
mdbook build "$work/book"
mdbook-mathscribe finish-epub \
  "$work/book/book/epub/Between the harmonics.epub" "$work/base.epub"
test -f "$work/book/book/html/part1/index.html"
test -f "$work/base.epub"
```

The first two versions must be 0.5.4. Keep this shell open for the later
guides. They use its PATH and ROOT, and each exercise starts with a fresh
copy. Open `$work/book/book/html/part1/index.html` and the finished
`$work/base.epub`. The equation shows the logarithm to base 2 of (n + 1)/n.
The example's literal listing stays visible. If the renderer is missing,
check its version and PATH before rebuilding. Finishing needs a new output
path and refuses to overwrite an existing archive.

The book has these source files.

```text
book.toml
edition.css
src/SUMMARY.md
src/part1/README.md
src/part1/second.md
src/part1/definition.md
src/part1/pairs/README.md
src/part1/precision.md
src/part1/beyond.md
src/part1/maths/ideal.toml
src/part1/maths/successor.toml
src/part1/data/c2.json
src/part1/data/population.json
src/part1/data/irregular.json
src/part1/maths/population.toml
src/part1/maths/irregular.toml
src/part1/population.md
src/part1/irregular.md
src/part1/evidence.md
src/part1/companion.md
src/companion.rs
```

The configuration enables the plugin after mdBook's index and links
preprocessors. The source README becomes `html/part1/index.html`. Its live equation
shows the logarithm to base 2 and the fraction (n + 1)/n. The four-backtick
listing remains visible as copyable Markdown. The TOML file is a Mathscribe
generated-domain document whose ID is `ideal`.

To write the equation in another chapter under `part1/`, insert this fence.

````markdown
```mathscribe,equation
calculation = "ideal"
expression = "interval"
```
````

The `maths/` directory makes its definitions visible to its parent directory
and descendants. Put a shared definition in `src/maths/` to make it visible
throughout the book. IDs come from the TOML document. An ancestor and descendant
cannot define the same ID. Set `directory` under `[preprocessor.mathscribe]`
to change the directory name to another single path component.

If the calculation is unknown, check the ID and the directory containing the
chapter's source file. If an equation option is misspelled, use exactly
`calculation` and `expression`, with nonempty string values. Rebuild after
correcting the source.

To show a fence literally, surround it with a longer fence, as in the example
chapter. Place live fences in standalone paragraphs. Fences inside lists or
block quotes currently produce a diagnostic. For content expanded by mdBook's
links preprocessor, calculation visibility follows the containing chapter's
source directory.

[Write a chapter](02-writing-a-chapter.md) shows typed inline values and comparisons.

The second chapter uses a C2 definition from the later sibling page.
[Share and move a calculation](03-sharing-calculations.md) shows how to extract
it, promote it and keep its input outside the published source.

The example continues through the C2 interval, the repeated-key question and
the precision comparison. Open `book/html/part1/pairs/index.html` for the keyboard
viewport. Open `book/html/part1/beyond.html` to compare the final supplied observation
with the generated domains. The ideal formula works at 128, while a formula
using `next(n)` ends at 127. The source note records each input kind.

The population page compares growth per day and shows an absent match at a
lower cutoff. The uneven observations use the next actual key. The evidence
appendix links the runnable Rust companion and explains the source notes.
