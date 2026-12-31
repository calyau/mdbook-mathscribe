# Changelog

## 0.1.0

Write a calculation once and use it throughout an mdBook. When a parameter
or input changes, rebuild the book to update the prose, equations, worked
examples and tables together.

- Define calculations in Markdown or share TOML files across chapters.
- Use `{{#ms …}}` references for values, units and selected rows. Display
  precision leaves the calculation and selection rule unchanged.
- Show the formula, substitute the actual operands and offer LaTeX source.
- Check a book, list its calculations, explain a result and find its uses
  with the `mdbook-mathscribe` command.
- Publish offline HTML and EPUB 3 with native MathML. The EPUB also includes
  a structured text reading of each expression.

[Between the harmonics](examples/between-the-harmonics/src/part1/precision.md)
shows how a rounded interval can look as though it passes a cutoff.
The [first-book guide](docs/guides/01-first-book.md) walks through the build.

This release targets mdBook 0.5.4 and requires Rust 1.95 or later.
For EPUB, use mdbook-epub 0.5.4 and run `mdbook-mathscribe finish-epub`
before validation. Building that renderer requires Rust 1.96 or later.
