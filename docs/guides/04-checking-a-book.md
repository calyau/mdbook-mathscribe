# Check and trace a book

Follow [Build your first mathematical book](01-first-book.md) to set ROOT
and put the isolated tools on PATH. Start this exercise with a fresh copy.
Keep the shell open for the commands below.

~~~sh
work=$(mktemp -d)
book="$work/book"
cp -R "$ROOT/examples/between-the-harmonics" "$book"
cd "$book"
mdbook --version
mdbook-mathscribe check
mdbook-mathscribe list
~~~

The host should report 0.5.4. The list shows the embedded `harmonics` definition
and the external `ideal`, `successor`, `population` and `irregular` files under `src/part1`. Scope is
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
grep -q '<math ' book/html/part1/second.html
grep -q '<table>' book/html/part1/second.html
grep -q '<caption>' book/html/part1/second.html
grep -q '<details class="mathscribe-latex">' book/html/part1/second.html
grep -q 'pairs/index.html' book/html/part1/second.html
~~~

Open `book/html/part1/second.html` and follow the link to the nested keyboard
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
grep -q '{{#ms unknown param:x}}' book/html/part1/second.html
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

## Change an input and repair it

Return to the repository root for this exercise. Keep the isolated installed
binaries on PATH as above. Each edit is made to a fresh copied book. Python 3
is used to change one JSON field. The build is explicit at each step.

~~~sh
cd "$ROOT"
work=$(mktemp -d)
book="$work/book"
cp -R examples/between-the-harmonics "$book"
cd "$book"
cp src/part1/data/c2.json "$work/original.json"
mdbook build
mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md
mdbook-mathscribe explain 'harmonics::first-below result:interval variant=narrow' --from src/part1/second.md
python3 - <<'PYTHON'
import json
from pathlib import Path
path = Path("src/part1/data/c2.json")
source = path.read_text()
frequency = json.loads(source)["series"][17]["frequency_hz"]
old = "1177.3150438526939"
assert source.count(old) == 1
path.write_text(source.replace(old, str(frequency * 1.01), 1))
PYTHON
mdbook build
mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md
mdbook-mathscribe explain 'harmonics::first-below result:interval variant=narrow' --from src/part1/second.md
mdbook-mathscribe explain 'harmonics::17 result:interval' --from src/part1/second.md
mdbook-mathscribe finish-epub "$book/book/epub/Between the harmonics.epub" "$work/changed-input.epub"
cp "$work/original.json" src/part1/data/c2.json
mdbook build
mdbook-mathscribe explain 'harmonics::first-below result:interval' --from src/part1/second.md
~~~

Initially the first matches are 17 and 19. After increasing the frequency
at 18, both select 18. Only intervals starting at 17 and 18 depend on that
frequency. The fixed row 17 changes and its worked substitution shows the new
frequency. The source digest stays fixed while the input digest changes.
Restoring the bytes restores the original result and digest. Replay of an
already captured run retains its original input. A fresh build reads the
new file. Inspect `book/html/part1/second.html` after each build to compare the
worked example, table and source note.

## Trace other inputs

From the copied book root, these commands expose the original and ordered
positions and the effective parameters.

~~~sh
mdbook-mathscribe explain 'population::slow result:rate' --from src/part1/population.md
mdbook-mathscribe explain 'population::2 result:rate variant=scaled' --from src/part1/population.md
mdbook-mathscribe explain 'irregular::2 result:ratio' --from src/part1/irregular.md
~~~

The population trace follows rate through growth and elapsed time to counts
and days. The first slow interval goes from sample 2 to 3, days 1 to 4.
The scaled run starts at threshold 0.75. The irregular trace follows key 2
to 5, with original indices 1 and 2 and ordered indices 0 and 1.

To see the two failure controls, append the following to a copied population
chapter and run `check`. The cutoff variant has no selected value. Remove the
added fence to repair the book. The selection display in the original page
remains valid.

~~~~markdown
```mathscribe,worked-example
calculation = "population"
expression = "rate"
at = "slow"
variant = "cutoff"
```
~~~~

For the other control, add `step = 1` under `[data]` in the copied
`src/part1/maths/irregular.toml`. The keys 2, 5 and 9 fail the declared-step
check. Remove the line and run `check` again.

Run the controls on the copied book from the input exercise above.

~~~sh
cd "$book"
cp src/part1/population.md "$work/population-original.md"
cat >> src/part1/population.md <<'MARKDOWN'

```mathscribe,worked-example
calculation = "population"
expression = "rate"
at = "slow"
variant = "cutoff"
```
MARKDOWN
if mdbook-mathscribe check; then
  echo 'Unexpected match' >&2
  exit 1
else
  echo 'Expected missing match'
fi
cp "$work/population-original.md" src/part1/population.md
cp src/part1/maths/irregular.toml "$work/irregular-original.toml"
awk '{print; if ($0 == "[data]") print "step = 1"}' \
  "$work/irregular-original.toml" > src/part1/maths/irregular.toml
if mdbook-mathscribe check; then
  echo 'Unexpected valid step' >&2
  exit 1
else
  echo 'Expected step diagnostic'
fi
cp "$work/irregular-original.toml" src/part1/maths/irregular.toml
mdbook-mathscribe check
mdbook build
~~~
