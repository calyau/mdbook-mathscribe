# Check and trace a book

Follow [Build your first mathematical book](01-first-book.md) to install
mdBook 0.5.4 and put its isolated bin directory on PATH. From the plugin
checkout, install the current plugin into a fresh root, retaining that host
on PATH. Start this exercise with a fresh copy.

~~~sh
work=$(mktemp -d)
cargo +1.95.0 install --path . --locked --offline --root "$work/install"
export PATH="$work/install/bin:$PATH"
mdbook --version
book="$work/book"
cp -R examples/between-the-harmonics "$book"
cd "$book"
mdbook-mathscribe check
mdbook-mathscribe list
~~~

The version should be `mdbook v0.5.4`. Keep the 0.5.4 host on PATH after
the plugin installation. The list shows the embedded `harmonics` definition
and the external `ideal` and `successor` files under `src/part1`. Scope is
the containing directory and its descendants. Definitions with the same ID
in disjoint directories are listed separately.

`check` evaluates every indexed definition, including unused definitions and
their data and arithmetic. The normal build evaluates definitions on demand.
It also checks each live request and its effective variant and precision.
An empty selection display or table range is valid. Requesting a value from
an empty selection fails. These commands do not build or write book files.

## Trace a value

Quote the exact text following `#ms` and supply an actual chapter path from
`SUMMARY.md`. The chapter establishes the definition scope.

~~~sh
mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md
mdbook-mathscribe explain 'harmonics::17 result:interval' --from src/part1/second.md
mdbook-mathscribe explain 'harmonics::first-below result:interval variant=narrow' --from src/part1/second.md
mdbook-mathscribe references harmonics
mdbook-mathscribe references harmonics --from src/part1/second.md
~~~

The first trace selects 17 and uses frequencies 1111.908652527544 and
1177.3150438526939 Hz. Its raw interval is 98.95459223036794 and its
published value is 98.95 cents. The narrow variant selects 19. The fixed
coordinate 17 remains unchanged. Derived traces follow actual operands,
including upstream derived rows. Positions are zero-based input indices.
Source and input digests identify the captured bytes. The input ID follows the
core's logical root convention. Reference locations and embedded definition
locations refer to the input after preceding built-ins, with one-based line
and column numbers.

## Repair a reference and inspect the build

Add a misspelled reference, check the diagnostic, and correct the ID.

~~~sh
printf '\nBroken reference: {{#ms harmoncs::17 result:interval}}\n' >> src/part1/second.md
if mdbook-mathscribe check; then
  echo 'Unexpected success'
else
  echo 'Expected unknown calculation'
fi
sed 's/harmoncs::17/harmonics::17/' src/part1/second.md > "$work/second.md"
cp "$work/second.md" src/part1/second.md
mdbook-mathscribe check
mdbook build
grep -q '<math ' book/part1/second.html
grep -q '<table>' book/part1/second.html
grep -q '<caption>' book/part1/second.html
grep -q '<details class="mathscribe-latex">' book/part1/second.html
grep -q 'pairs/index.html' book/part1/second.html
~~~

Open `book/part1/second.html` and follow the link to the nested keyboard
chapter. Inspect the MathML equation, the table caption and scoped headers,
and the LaTeX disclosure. The source JSON under `src/` can be copied into
the output. To keep inputs private, use the [shared calculation guide](03-sharing-calculations.md).

## Teach literal syntax

With the default links preprocessor before Mathscribe, write two backslashes
before a literal prose directive. An inline code span or a longer outer fence
also preserves the example.

~~~~sh
cat >> src/part1/second.md <<'MARKDOWN'

Literal prose: \\{{#ms unknown param:x}}

Inline code: `{{#ms unknown param:x}}`

````markdown
```mathscribe,equation
calculation = "unknown"
expression = "interval"
```
````
MARKDOWN
mdbook-mathscribe check
mdbook build
grep -q '{{#ms unknown param:x}}' book/part1/second.html
~~~~

A single on-disk backslash is consumed by links and can leave a live request.
The CLI reproduces the preceding native index and links transforms without
running external commands. It supports mdBook 0.5.4 HTML. Earlier external
preprocessors and unescaped file-reading links helpers such as `include`
and `rustdoc_include` are rejected, including inside code fences. Place
Mathscribe before an unsupported preprocessor when that order matches the
intended source context. Missing chapters and paths outside the source root
are rejected without creating files.

The read-only loader limits each book.toml, SUMMARY.md and chapter read to
4 MiB. Definition and input limits are 65,536 bytes and 1 MiB respectively.
