---
name: mdbook-mathscribe
description: Publish generated Mathscribe equations in mdBook HTML.
---

# mdbook-mathscribe

| Task | Guide |
| --- | --- |
| Install, configure and build a first book | [First book](../../docs/guides/01-first-book.md) |

Use mdBook 0.5.4 and HTML. Put generated TOML definitions directly in a
`maths/` directory. Its parent scope applies to descendants. Write
`mathscribe,equation` fences with `calculation` and `expression` string options.
Use a longer outer fence for literal examples.

Run `mdbook build` and inspect the rendered equation and any literal listing.
Check stderr for the source location and visible IDs when a build fails.
