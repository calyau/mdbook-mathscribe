# Write a chapter with inline values

Follow [Build your first book](01-first-book.md) to install the binaries and
put them on PATH. Start with a fresh copy of the example.

```sh
work=$(mktemp -d)
book="$work/book"
cp -R examples/between-the-harmonics "$book"
mdbook build "$book"
open "$book/book/part1/second.html"
```

The C2 chapter uses `harmonics` from `src/part1/definition.md`. Its input is
`src/part1/data/c2.json`. The definition is visible throughout `src/part1/`.
The first pair below 100 cents is 17–18, separated by approximately 98.95
cents. Partials 22–23 share F♯6, MIDI 90.

## Insert values in prose

Copy these references into a paragraph. The document and selector are required.
A named selection supplies its first matching coordinate. A decimal integer
supplies the actual input coordinate.

```markdown
At {{#ms harmonics param:threshold precision=0}} cents, the first pair
starts at {{#ms harmonics::first-below coordinate}} and continues at
{{#ms harmonics::first-below next:partial}}. Its separation is
{{#ms harmonics::first-below result:interval}}.

The repeated key is {{#ms harmonics::first-repeated-key field:midi.name}},
MIDI {{#ms harmonics::first-repeated-key field:midi.number}}.
The first partial of that pair is {{#ms harmonics::22 coordinate}}.
Its MIDI number is {{#ms harmonics::22 field:midi.number}}.
At coordinate 17 the interval is {{#ms harmonics::17 result:interval}}.
```

`param:` reads an effective parameter. `coordinate` reads the input key,
`field:` reads an input path, and `result:` reads a derived column.
`next:` reads a field from the next ordered input row and requires a named
selection. It follows the actual successor even when keys have gaps.
An absent match or successor fails the build. Use an explicit selection view
when explaining absence once that view is available.

Numbers default to two decimal places. Set `precision=0` through `precision=15`
once per reference. Integer input fields and text keep their types. A result's
unit is included automatically. The threshold parameter has no unit, so write
“cents” in the sentence. Precision changes the display only.

Use an equation fence for the relationship itself.

````markdown
```mathscribe,equation
calculation = "harmonics"
expression = "interval"
variant = "narrow"
```
````

## Compare a threshold and make a real edit

The example's `book.toml` declares the named comparison.

```toml
[preprocessor.mathscribe.variants.narrow]
threshold = 90
```

`{{#ms harmonics::first-below coordinate variant=narrow}}` selects the first
match with that override. Each comparison begins with the same captured base.
A fixed reference such as `{{#ms harmonics::17 result:interval}}` remains
98.95 cents.

Change the actual definition and rebuild. The following command edits the
copied source file. Reopen the rebuilt page to check the values.

```sh
sed 's/^threshold = 100$/threshold = 90/' "$book/src/part1/definition.md" > "$work/definition.md"
cp "$work/definition.md" "$book/src/part1/definition.md"
mdbook build "$book"
open "$book/book/part1/second.html"
```

The default now selects 19–20 at 88.80 cents. The named narrow comparison
also selects 19–20, and the fixed value at 17 remains 98.95 cents.
The repeated key remains F♯6, MIDI 90.

If a reference fails, check its explicit selector and the definition's scope.
For example, `::17 next:partial` requires a named selection. Use
`::17 field:partial` for the fixed row. An unknown variant must be declared
under `preprocessor.mathscribe.variants`. The diagnostic identifies the
chapter and source position.

Live references work in prose paragraphs, including ordinary emphasis.
Explicit link labels can contain live references. Autolinks, email links and
collapsed or shortcut reference labels remain literal because they supply the
target or lookup key. Code spans, code blocks, link destinations, images, raw
HTML and escaped openers remain
literal. Live references in lists and block quotes are unsupported. Use a
standalone paragraph and a longer outer fence to teach literal syntax.

See the [Mathscribe guides](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147/docs/guides)
for native document semantics and numerical methods.
