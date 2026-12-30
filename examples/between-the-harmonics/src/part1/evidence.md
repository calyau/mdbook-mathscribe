# Reading the evidence

Start with the [runnable Rust companion](companion.html). From the repository
root, with Rust 1.95 and the locked dependencies cached, run

```sh
cargo +1.95.0 run --offline --locked --example harmonics-companion
cargo +1.95.0 test --offline --locked --example harmonics-companion
```

The scalar record retains the authored expression, bindings and substituted
LaTeX. The forward C2 interval is approximately 98.954592 cents and reversing
the ratio gives approximately −98.954592 cents. The named calculation supplies
the cents label. These frequencies are supplied C2 teaching values.

The sensor's coordinate-ordered values are 6, 2, 6, 9. Above 4, coordinates
1, 3 and 4 remain. The first minimum is at 1, the maximum at 4 and the mean
is 7. Above 9, the count is zero and the first row, extrema and mean are absent.

The companion also compares two predicates on the ideal domain. Both select
coordinates 17–128 at the default cutoff. The mean of the left operands of
`interval < threshold` is about 31.326047 cents. For
`threshold > interval` it is 100, since the left operand is the threshold.
The native document format has no reduction expression.

## Trace the inputs

From the copied book root, run

```sh
mdbook-mathscribe explain 'population::slow result:rate' --from src/part1/population.md
mdbook-mathscribe explain 'population::2 result:rate variant=scaled' --from src/part1/population.md
mdbook-mathscribe explain 'irregular::2 result:ratio' --from src/part1/irregular.md
```

The population trace follows rate through growth and elapsed time to counts,
days and scale. The first slow interval uses counts 20 and 80 on days 1 and 4.
The irregular trace identifies key 2 at original index 1, ordered index 0,
and key 5 at original index 2, ordered index 1. Indices start at zero.

## Literal examples and LaTeX

For literal prose on disk, put the two-backslash prefix `\\` immediately
before the directive `{{#ms harmonics param:threshold}}`. The links
preprocessor consumes one backslash. Inline code and longer outer fences
also preserve examples. A Rust fence remains a listing even when it contains
Mathscribe-looking text.

````rust
// Literal text for an author:
let reference = "{{#ms harmonics param:threshold}}";
````

Open the LaTeX source disclosure beside an equation or worked example to copy
the materialised expression. The provenance notes identify the source and
captured input by digest. The [checking exercise](population.html) uses synthetic
counts; the C2 frequencies are supplied teaching data, not measurements made
by this book.
