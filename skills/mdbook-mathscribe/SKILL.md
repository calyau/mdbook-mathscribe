---
name: mdbook-mathscribe
description: Publish generated and external Mathscribe equations in mdBook HTML.
---

# mdbook-mathscribe

| Task | Guide |
| --- | --- |
| Install, configure and build a first book | [First book](../../docs/guides/01-first-book.md) |
| Extract, promote and protect calculation inputs | [Share calculations](../../docs/guides/03-sharing-calculations.md) |

Use mdBook 0.5.4 and HTML. Define native TOML in a
`mathscribe,define` fence or directly in a `maths/` directory. Its parent
scope applies to descendants. Use `mathscribe,equation` fences with
`calculation` and `expression` string options. Keep live fences outside lists
and quotes. Use a longer outer fence for literal examples.

Run `mdbook build`, inspect the rendered equation and check stderr for
source locations. Verify moved definitions against their rebased data paths.
