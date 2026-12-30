# Publish editions and share a packaged book

Start with [First book](01-first-book.md) in the source root. Keep ROOT and
the tool PATH in this shell. The commands below create a new package and
install only its shipped files into a private directory. Locked registry
dependencies must be cached for offline installation.

## Install the archive

```sh
cd "$ROOT"
pub=$(mktemp -d)
cargo +1.95.0 package --offline --locked --target-dir "$pub/target"
mkdir "$pub/unpacked"
tar -xzf "$pub/target/package/mdbook-mathscribe-0.1.0.crate" -C "$pub/unpacked"
package="$pub/unpacked/mdbook-mathscribe-0.1.0"
cargo +1.95.0 install --offline --locked --path "$package" --root "$pub/install"
export PATH="$pub/install/bin:$PATH"
mdbook-mathscribe --version
mdbook --version
mdbook-epub --version
cp -R "$package/examples/between-the-harmonics" "$pub/book"
(cd "$pub/book" && mdbook-mathscribe check && mdbook-mathscribe list)
mdbook build "$pub/book"
mdbook-mathscribe finish-epub "$pub/book/book/epub/Between the harmonics.epub" "$pub/base.epub"
test -f "$pub/book/book/html/index.html"
test -f "$pub/base.epub"
```

Open `$pub/book/book/html/index.html` in a browser and `$pub/base.epub`
in an EPUB reader.
The host and renderer must report 0.5.4. The raw EPUB is under `book/epub`.
The finishing command takes two explicit paths and refuses an existing
output. If finishing reports an existing file, choose a new name. It checks
and repairs bounded archive metadata, including MathML declarations.
Validate the finished file independently with EPUBCheck 5.4.0, for example
`epubcheck "$pub/base.epub"` when that executable is installed. Expect zero
errors and warnings. The renderer requires Rust 1.96 to build, independently
of the plugin's Rust 1.95.0. A compatible prebuilt 0.5.4 renderer also works.

## Rebuild after an edit

```sh
sed 's/^threshold = 100$/threshold = 90/' "$pub/book/src/part1/definition.md" > "$pub/definition.md"
cp "$pub/definition.md" "$pub/book/src/part1/definition.md"
mdbook build "$pub/book"
mdbook-mathscribe finish-epub "$pub/book/book/epub/Between the harmonics.epub" "$pub/threshold90.epub"
(cd "$pub/book" && mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md)
```

The first pair moves to 19–20 at 88.80 cents. Fixed row 17 remains 98.95
cents and 22–23 still share F♯6, MIDI 90. Compare the HTML page
`$pub/book/book/html/part1/second.html` and the two finished EPUBs.
The EPUB reading includes the complete structural alternative alongside
native MathML. Inspect long expressions by focusing and scrolling their
regions. Print styles wrap table cells. Actual reader support varies.

## Stage the paired HTML book

This optional helper requires Python 3.9 or newer and the actual
mdbook-plotters source at revision
`86db201c8dedf670dd8c0c7b634421659ae1e2f6`. The plugin is built separately
from that local checkout. Set PLOTTERS_REPO to its location before running
these commands. The standalone Mathscribe binary does not require Python.

```sh
: "${PLOTTERS_REPO:?Set PLOTTERS_REPO to the local checkout}"
mkdir "$pub/plotters-src"
git -C "$PLOTTERS_REPO" archive 86db201c8dedf670dd8c0c7b634421659ae1e2f6 | tar -x -C "$pub/plotters-src"
cargo +1.95.0 install --offline --locked --path "$pub/plotters-src" --root "$pub/plotters-install"
python3 "$package/scripts/stage-paired-example.py" \
  --mathscribe "$pub/install/bin/mdbook-mathscribe" \
  --plotters "$pub/plotters-install/bin/mdbook-plotters" --mdbook "$(command -v mdbook)" \
  --output "$pub/mathscribe-first" --order mathscribe-first
python3 "$package/scripts/stage-paired-example.py" \
  --mathscribe "$pub/install/bin/mdbook-mathscribe" \
  --plotters "$pub/plotters-install/bin/mdbook-plotters" --mdbook "$(command -v mdbook)" \
  --output "$pub/plotters-first" --order plotters-first
(cd "$pub/mathscribe-first" &&
  mdbook-mathscribe check &&
  mdbook-mathscribe list &&
  mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md &&
  mdbook-mathscribe references harmonics)
if (cd "$pub/plotters-first" && mdbook-mathscribe check); then
  echo 'Unexpected CLI success' >&2
  exit 1
else
  echo 'Expected earlier external preprocessor diagnostic'
fi
```

Open each staged `book/index.html` and `book/part1/second.html` under its
output directory. Both orders build HTML figures and downloadable projections.
Only the staged copies permit Plotters source writes. Use a new output
directory outside the package for each run. On failure the helper retains
its new partial directory for inspection. Plotters is HTML-only. With
Plotters first, author CLI commands reject the earlier external processor
because they cannot reproduce its transformed source. Use Mathscribe first
for check, list, explain and references.

The helper moves the shared definition to `src/part1/maths/harmonics.toml`.
Use the Mathscribe-first copy to change the shared source and rebuild.
The helper rebases the data path to the original copied JSON. The figure
annotation, prose and fixed table then use the same source.

```sh
sed 's/^threshold = 100$/threshold = 90/' "$pub/mathscribe-first/src/part1/maths/harmonics.toml" > "$pub/harmonics.toml"
cp "$pub/harmonics.toml" "$pub/mathscribe-first/src/part1/maths/harmonics.toml"
mdbook build "$pub/mathscribe-first"
(cd "$pub/mathscribe-first" && mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md)
```

The new annotation is 19–20 / 88.80 cents. The fixed 16–19 table and repeated
22–23 key remain unchanged. To test a changed input, restore the threshold and
change only frequency 18. The following edit changes intervals 17 and 18.

```sh
cp "$package/examples/between-the-harmonics/src/part1/data/c2.json" "$pub/original-c2.json"
cp "$package/examples/between-the-harmonics/src/part1/data/c2.json" "$pub/mathscribe-first/src/part1/data/c2.json"
sed 's/^threshold = 90$/threshold = 100/' "$pub/mathscribe-first/src/part1/maths/harmonics.toml" > "$pub/harmonics-base.toml"
cp "$pub/harmonics-base.toml" "$pub/mathscribe-first/src/part1/maths/harmonics.toml"
python3 - "$pub/mathscribe-first/src/part1/data/c2.json" <<'PYTHON'
import json, sys
from pathlib import Path
path = Path(sys.argv[1])
source = path.read_text()
frequency = json.loads(source)["series"][17]["frequency_hz"]
old = "1177.3150438526939"
assert source.count(old) == 1
path.write_text(source.replace(old, str(frequency * 1.01), 1))
PYTHON
mdbook build "$pub/mathscribe-first"
(cd "$pub/mathscribe-first" && mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md)
cp "$pub/original-c2.json" "$pub/mathscribe-first/src/part1/data/c2.json"
mdbook build "$pub/mathscribe-first"
```

The changed first pair is 18–19 at 76.38 cents. The restored source returns
to 17–18 at 98.95 cents. Follow the current figure's download link to inspect
the public projected values, and compare the prose, table and annotation.

## Tool and method matrix

| Tool or method | Tested route and limit |
| --- | --- |
| mdBook 0.5.4 HTML | Native MathML, focusable scrolling and semantic tables. |
| mdbook-epub 0.5.4 | EPUB 3 plus explicit finish-epub; native MathML and a visible structural reading from the same core. EPUBCheck 5.4.0 independently validates conformance. |
| EPUB.js 0.3.93 / JSZip 3.10.2 | Tested in nonpersistent WKWebView. Reader and assistive technology behavior can vary. |
| Other renderers | Unsupported. |
| Mermaid 0.17.1 | Before Mathscribe, with local JavaScript assets. Its built 0.5.0 warning was observed. |
| Admonish 1.20 | Fails parsing with mdBook 0.5.4. An ordinary note adjacent to a math block works. Nested callouts are unverified. |
| OTH image helper a017 | Reads legacy sections and is inert for 0.5 items. A genuine nested PNG works natively with the 0.5.4 EPUB renderer with or without the helper. |
| mdbook-plotters at the pinned revision | Both HTML orders build. Source writes are enabled only in the staged copy. Earlier Plotters is rejected by the author CLI. |

The [checking guide](04-checking-a-book.md) covers diagnostics and input edits.
