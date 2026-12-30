# Build your first mathematical book

These commands start in a checkout of mdbook-mathscribe. They use Rust 1.95
and mdBook 0.5.4 with the HTML renderer. Both binaries install into a fresh
temporary directory, preserving your existing mdBook installation.

For the offline commands below, install the Rust 1.95 toolchain first and
ensure the required crate sources and dependencies are cached. For a connected
first installation, omit `--offline` from both `cargo install` commands below
to download the prerequisites. Once the downloads are cached, repeat the
commands with `--offline`.

```sh
work=$(mktemp -d)
cargo +1.95.0 install mdbook --version 0.5.4 --locked --offline --root "$work/install"
cargo +1.95.0 install --path . --locked --offline --root "$work/install"
export PATH="$work/install/bin:$PATH"
mdbook --version
cp -R examples/between-the-harmonics "$work/book"
mdbook build "$work/book"
open "$work/book/book/part1/index.html"
```

The version output should say `mdbook v0.5.4`. Keep this shell open while
following the example. The installed binaries and copied book live under
`$work`.

The book has these source files.

```text
book.toml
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
src/companion.rs
```

The configuration enables the plugin after mdBook's index and links
preprocessors. The source README becomes `part1/index.html`. Its live equation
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
the precision comparison. Open `part1/pairs/index.html` for the keyboard
viewport. Open `part1/beyond.html` to compare the final supplied observation
with the generated domains. The ideal formula works at 128, while a formula
using `next(n)` ends at 127. The source note records each input kind.

The population page compares growth per day and shows an absent match at a
lower cutoff. The uneven observations use the next actual key. The evidence
appendix links the runnable Rust companion and explains the source notes.
