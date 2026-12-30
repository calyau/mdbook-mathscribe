# Share and move a calculation

Start with the [first book](01-first-book.md) instructions. Keep ROOT and the
isolated install's PATH in the same shell. This exercise uses a fresh copy.

```sh
work=$(mktemp -d)
book="$work/book"
cp -R "$ROOT/examples/between-the-harmonics" "$book"
mdbook build "$book"
grep -o '<math[^>]*>.*</math>' "$book/book/html/part1/second.html" > "$work/before.math"
```

The equation and fixed table in `src/part1/second.md` use `harmonics`, defined in
`src/part1/definition.md`. The definition disappears from the rendered page.
The selection and worked example also use it. Its data path is relative to that defining file. The formula uses the next
frequency divided by the current frequency.

## Extract the definition

Copy the native TOML body to a file under the same directory's `maths/`.
Rebase the data path and remove the original fence. The commands below extract
the actual sample body and preserve the equation reference.

```sh
mkdir -p "$book/src/part1/maths"
awk '
  $0 == "```mathscribe,define" { inside=1; next }
  inside && $0 == "```" { exit }
  inside { sub(/source = "data\/c2.json"/, "source = \"../data/c2.json\""); print }
' "$book/src/part1/definition.md" > "$book/src/part1/maths/harmonics.toml"
awk '
  $0 == "```mathscribe,define" { inside=1; next }
  inside && $0 == "```" { inside=0; next }
  !inside { print }
' "$book/src/part1/definition.md" > "$work/definition.md"
cp "$work/definition.md" "$book/src/part1/definition.md"
mdbook build "$book"
grep -o '<math[^>]*>.*</math>' "$book/book/html/part1/second.html" > "$work/extracted.math"
cmp "$work/before.math" "$work/extracted.math"
```

The `cmp` command should finish silently. A missing data file usually means
the path was not rebased from `maths/`. The file should contain
`source = "../data/c2.json"`.

## Promote to the whole book

Move the definition to `src/maths/` and rebase its source again. Its ID now
works throughout the book. The equation remains unchanged.

```sh
mkdir -p "$book/src/maths"
awk '{ sub(/source = "..\/data\/c2.json"/, "source = \"../part1/data/c2.json\""); print }' \
  "$book/src/part1/maths/harmonics.toml" > "$book/src/maths/harmonics.toml"
rm "$book/src/part1/maths/harmonics.toml"
mdbook build "$book"
grep -o '<math[^>]*>.*</math>' "$book/book/html/part1/second.html" > "$work/promoted.math"
cmp "$work/before.math" "$work/promoted.math"
```

A second definition with the same ID in a descendant directory conflicts,
even if it is unused. Try the collision and remove it to repair the book.

```sh
cp "$book/src/maths/harmonics.toml" "$book/src/part1/maths/collision.toml"
if mdbook build "$book"; then
  echo "Unexpected success"
else
  echo "Expected duplicate calculation diagnostic"
fi
rm "$book/src/part1/maths/collision.toml"
mdbook build "$book"
```

## Keep input outside the published source

Files under `src/` may be copied into the HTML book. Set a book-relative
`data-root` to mirror the source-relative definition layout outside `src/`.
The promoted C2 document asks for `../part1/data/c2.json` from its
`maths/` directory, so its private file belongs at
`private/part1/data/c2.json`.

```sh
mkdir -p "$book/private/part1/data"
for input in c2.json population.json irregular.json; do
  mv "$book/src/part1/data/$input" "$book/private/part1/data/$input"
done
awk '
  { print }
  $0 == "[preprocessor.mathscribe]" { print "data-root = \"private\"" }
' "$book/book.toml" > "$work/book.toml"
cp "$work/book.toml" "$book/book.toml"
mdbook build "$book"
grep -o '<math[^>]*>.*</math>' "$book/book/html/part1/second.html" > "$work/private.math"
cmp "$work/before.math" "$work/private.math"
for input in c2.json population.json irregular.json; do
  test ! -e "$book/book/html/part1/data/$input" || exit 1
done
test ! -e "$book/book/html/private"
```

Finish the current EPUB to a new path and inspect its packaged resources.

```sh
mdbook-mathscribe finish-epub "$book/book/epub/Between the harmonics.epub" "$work/private.epub"
python3 - "$work/private.epub" <<'PYZIP'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
    names = archive.namelist()
    assert not any(n.endswith(("/c2.json", "/population.json", "/irregular.json")) for n in names)
    print("Private inputs absent from EPUB")
PYZIP
```

The output retains the equation. The private root changes input resolution
only. Definitions still follow the same source-directory visibility rule.
Contained relative paths may use `..`. Absolute paths, URLs, escaping symlinks
and oversized files are rejected. Definition files and directories must be
physical entries under the source root; symlink aliases for definitions are
unsupported.

For the native schema and mathematical semantics, see the
[Mathscribe guides](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147/docs/guides).

After each move, the worked substitutions, selection and table retain their
values. A provenance view records the new logical location and run identity.
The source digest also changes when the native path is rebased. The input
digest stays the same while the input bytes remain unchanged. Use the
[writing guide](02-writing-a-chapter.md) to inspect the provenance view.
