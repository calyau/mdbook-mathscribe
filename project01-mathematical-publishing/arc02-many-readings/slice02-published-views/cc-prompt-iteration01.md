# CC correction 01 · Numeric configuration boundary

Same approved CC role/settings and source ownership, baseline clean 7b8adbc858f17ce13239699409b6e15aadf58079. Original prompt is preserved. Read this prompt, current slice plan/ledger and Runtime/config parsing tests before edits; confirm the complete required skill entrypoints have now been recovered in bounded reads and are loaded before this correction. Prior initial timing defect remains recorded, not retroactively cured. No remote/core/main/other-slice work.

Independent CDC reproduced 36 tests, strict Rust gates, a fresh offline install and actual 0.5.4 HTML, 33 raw/32 adjacent/128 ideal/127 successor numerical oracles and a real default100→90 source edit. One contract defect remains: a deliberately authored nonnumeric override is accepted as numeric when it imitates the serde_json private-number table introduced by the workaround.

Actual book.toml counterexample under variants.narrow:

```toml
threshold = { "$serde_json::private::Number" = "90" }
```

The installed actual host build succeeds, but structural nonnumbers must fail. Genuine fractional variant.precise threshold98.953 must keep working via actual host and direct protocol. Do not bless a table by its marker key or stringify/parse arbitrary structures. Prefer deserializing the configuration directly to a typed map of numeric f64 overrides through Config.get, followed by existing finite/name validation; verify that native Config parsing and protocol numbers follow the same typed boundary. Inspect pinned Config.get and serialization behavior before selecting the fix. If a custom numeric visitor is necessary, constrain it to actual numeric serde visits, not marker-shaped authored objects. No generic compatibility layer or input-guessing.

Keep unknown parameter binding validation at use time and valid unused variants arithmetically inert. Reject strings, booleans, arrays, nested tables (including private-marker-shaped objects), NaN/Inf and malformed variant structure. Preserve integer/fractional genuine number success, same cache/effective-bit identity, provenance and all existing view/CLI preparation boundaries. Add direct and real0.5.4 discriminating regression controls for marker table rejection beside genuine98.953 acceptance, plus retained existing negatives. Error stdout stays empty and message points to numeric overrides/configuration without payload leakage.

Allowed changes narrowly runtime.rs/main.rs configuration seam and affected tests; docs only if accurate observed user behavior requires it. Run full Rust gates and actual host fractional/invalid-marker controls after a completed current build. Commit with both existing coauthor trailers, append the initial closing report with correction/evidence, release source/build ownership explicitly. Five-iteration limit unchanged; proposed done is not CDC acceptance.
