---
name: mdbook-mathscribe
description: Write, check and publish Mathscribe calculations in mdBook HTML and EPUB editions.
---

# mdbook-mathscribe

| Task | Guide |
| --- | --- |
| Install and build | [First book](../../docs/guides/01-first-book.md) |
| Write values and views | [Writing](../../docs/guides/02-writing-a-chapter.md) |
| Move definitions and protect inputs | [Sharing](../../docs/guides/03-sharing-calculations.md) |
| Trace and repair a book | [Checking](../../docs/guides/04-checking-a-book.md) |
| Package, finish EPUB and pair tools | [Publishing](../../docs/guides/05-publishing-and-sharing.md) |

Use mdBook 0.5.4 for HTML and mdbook-epub 0.5.4 for EPUB.
Finish EPUB to a new path.
Define native TOML in a `mathscribe,define` fence or a scoped `maths/`
directory. Keep live fences and references outside lists and quotes. Use
longer fences or inline code for literal syntax. A prose literal needs two
on-disk backslashes before the opener when links runs first.

Use `{{#ms DOCUMENT param:NAME}}` or an explicit anchor with `coordinate`,
`field:PATH`, `next:PATH` or `result:NAME`. Set precision 0–15 or a named
variant once per reference. The equation, worked-example, selection, table
and provenance views use native TOML options described in Writing.

From the book root, run `mdbook-mathscribe check`, `list`, `explain` with
a reference body and `--from` chapter, or `references ID` to find uses.
The HTML CLI rejects earlier external preprocessors. Inspect the built
values and rebase moved data paths. The [Rust companion](../../examples/between-the-harmonics/src/companion.rs)
and [Mathscribe guides](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147/docs/guides)
cover the separate API and core semantics.
