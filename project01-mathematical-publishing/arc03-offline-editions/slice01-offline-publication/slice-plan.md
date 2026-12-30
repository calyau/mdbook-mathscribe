# Slice 01 · An offline publication a reader can use

**v1.3 · Independently reclosed** · Source46a5f80 in `.worktrees/arc03` / `feature/offline-editions`.

Implement arc-plan edition decision through installed binary and full example; include local styles, tested route and actual EPUB validation. CC owns source/index only, plus this slice closing-report and artifacts. CDC owns all other planning. Root supplies actual reading-system checks. Durable optional evidence belongs in `artifacts/`; intake/readback and command evidence can stay in closing-report without extra files. Deliverable source/docs/examples/skill stay in source.

## Author readiness

Inspected main/prepared/runtime/views/host/CLI, protocol tests, Cargo manifest, example, library PublishedMath implementation and original design edition constraints at46a5f80. Mathscribe publication produces native MathML with exact operands and complete domain but no plain-text API; text projection must retain structural notation without re-evaluation. `Runtime::publish` currently calls View::render, so thread an edition choice through publication only, leaving evaluation/cache semantics untouched. `main` handles supported renderer and protocol; CLI finishing must dispatch before Host::load. roxmltree0.21.1 and zip6.0.0 cached. Error guidance EH-01 uses recoverable Result for package/notation failures; Boundaries and knowledge keeps arithmetic/core versus edition/archive ownership. Falsifiable tests require nontrivial grouping and raw operands, not just presence of text. Full readiness is in issued prompt implementation spine; no unresolved consequential design.

## Assignment history

- 2026-12-30 · `cc-prompt.md`, initial, superseded before first candidate return by iteration01.
- 2026-12-30 · `cc-prompt-iteration01.md`, predecessor cc-prompt.md, returned proposed-done at968babe, E3 returned by CDC: demonstrated creator-role correction and readable domain/companion fidelity.
- 2026-12-30 · `cc-prompt-iteration02.md`, predecessor iteration01, accepted at5536654: reproduced wrong unique-identifier/nav media semantics corrected, report-source reconciled. Current assignment: `cc-prompt-iteration02.md` (accepted).

## Exit

E1–E6 independently accepted; CC proposed-done is not acceptance. Actual reader gate may be supplied by root while CC completes other work. Five corrective iterations max; no new scope or remote action.

## Version History

- v1.1 · 2026-12-30 · Closed E1–E6 after two preserved refinements and independent actual edition/reader/archive reproduction at5536654.

- v1.2 · 2026-12-30 · Root/CDC print670 countercase reopens E4, assigned to existing final Slice03 publication/guide increment. Prior850 evidence retained only within its observed scope.

- v1.3 · 2026-12-30 · Existing Slice03 owned and independently reproduced the bounded print repair; E4 reclosed at b443cc1 without resetting prior iteration history or changing criteria.
