# Publishing mathematical explanations in mdBook

**Project 01 · Vision sketch · Source baseline `5bacc9c`**

A chapter might introduce an idea with a figure, offer a short numerical example in a sidebar and leave the full derivation for another chapter. The author should be able to point each passage at the same calculation. A reader should be able to check where a number came from without having to run a notebook.

## The page we want to write

Assume `calculations/harmonics.toml` beside the chapter's `data/` directory. The example in Mathscribe's planning branch defines `interval` and the selection `first-below`. This is proposed author syntax.

````markdown
The first interval below {{#mathscribe calculations/harmonics.toml threshold}} cents
begins at partial {{#mathscribe calculations/harmonics.toml first-below.partial}}.

```mathscribe
calculation = "calculations/harmonics.toml"
expression = "interval"
display = "equation"
```

```mathscribe
calculation = "calculations/harmonics.toml"
expression = "interval"
display = "worked-example"
at = "first-below"
precision = 2
```

```mathscribe
calculation = "calculations/harmonics.toml"
display = "table"
columns = ["partial", "midi.name", "interval"]
range = [16, 19]
precision = 2
```
````

At 100 cents the sentence says 17. The worked example shows a ratio of frequencies for 18 and 17, then approximately 98.95 cents. At 90 cents the sentence says 19 and the example becomes 88.80 cents. The four table rows retain their values. Allow a reader to skip an OTH maths sidebar without losing the musical argument. The author controls all surrounding prose, including the interpretation.

## Ownership and roadmap

1. **Arc 01 · One equation in a real book.** Given the core's file reader and equation output, implement a Rust mdBook preprocessor with a renderer support check, clean JSON stdout, stderr diagnostics and a tiny HTML fixture. Parse Markdown boundaries, preserve code examples and reject conflicting options. Resolve chapter-relative paths inside allowed book roots, then resolve data relative to the calculation. Report chapter, fence, field and source position.
2. **Arc 02 · A worked explanation.** Once Mathscribe exposes selections, substitutions, table cells and scalar references, add the remaining views above. Use one evaluation per distinct dependency set in a build. Never substitute directives in literal code. Fail unresolved references with context. Test no match, repeated use, nested chapters, changed data and changed precision. Keep HTML escaping and Markdown placement here. The core owns mathematical notation and rounding.
3. **Arc 03 · Offline editions.** Package the same chapter for HTML and EPUB. Compare native MathML where supported with a local accessible fallback. Check actual reading systems, neighbouring admonitions, manifest entries, paths, text alternatives and a rebuild without connectivity. Publish a minimal book, author guide and compatibility matrix with the crate.

The preprocessor depends on [Mathscribe](https://github.com/calyau/mathscribe). A sibling [figure preprocessor](https://github.com/calyau/mdbook-plotters) can consume the same file independently in either order. External files are the initial sharing mechanism. An inline definition such as `id = "harmonics"` with `display = "none"` and later `@harmonics` references needs a separate decision on namespace, preprocessor order and lifetime across processes.

**Done** when a clean downstream book builds offline in both formats and changing one parameter updates all dependent references while preserving literal text. Plugin-specific syntax and renderer choices are provisional. No chart engine, arbitrary shell execution or embedded music theory.

## Authority and current state

Duncan requested a planning sketch. All arcs remain prospective. Before implementation, agree the detailed design and the first active arc, open its ledger and prepare the first slice. The default two-contributor workflow assigns design and review to CDC, implementation and proposed closure to a separate CC, and handoff, scope decisions and integration authority to Duncan. Record independent slice checks in `cdc-verification.md`. No publication is scheduled.

## Version History

- v1.0 · 2026-12-29 · Initial roadmap from the OTH authoring experiments. See the [project ledger](ledger.md).
