# CC iteration01 · Source-grounded publication usability clarification

Execute this active refinement of initial `cc-prompt.md` before returning the first candidate. Previous prompt remains preserved. Identity: Project01 / Arc03 / Slice01, iteration01, current source worktree feature/offline-editions from46a5f80 plus your in-progress changes; no prior source candidate accepted. CDC `/root/cdc03` remains reviewer, CC gpt-6-luna high retains sole source/index ownership. All original scope/manifest/authority, E1–E6, output/validation/commit and return contracts remain binding. Required-full: this prompt and current slice-plan/ledger; required-section: initial prompt edition, validation and return sections (already fully loaded initially), arc-plan edition decision. Record source state/loaded extents and changed-contract readback before affected work. No new investigation, external action or scope is authorized.

## Exact observed renderer shape and safe correction

CDC independently reproduced actual mdbook0.5.4/mdbook-epub0.5.4 with authored metadata at `/private/tmp/arc03-cdc/authored-book/book/epub/Between the harmonics.epub`. Its OPF metadata contains exactly:

```xml
<dc:language id="epub-creator-0">en</dc:language>
<dc:creator id="epub-creator-0">Mathscribe teaching examples</dc:creator>
<meta refines="#epub-creator-0" property="role" scheme="marc:relators">aut</meta>
```

Do not omit author metadata to avoid this everyday publishing defect. Explicitly allow this narrow known safe repair: when a duplicate metadata ID belongs to exactly one DC language and exactly one DC creator, the sole permitted referencing nodes are OPF metadata `meta` refinements with `property="role"`, `scheme="marc:relators"` and text `aut`. Retain the creator ID and its role reference, give the language node a fresh collision-free unique ID. If no references exist, the ordinary safe duplicate metadata repair still applies. Unknown duplicate combinations, conflicting/unknown refinements, identifier/spine/manifest references or other ambiguous roles must fail rather than guess. Validate after repair. A disjoint fresh ID must not collide with any OPF ID. Multiple authors each have distinct creator IDs; test two authors as well as zero/one and ambiguous negative controls. This supplements the initial safe-correction contract using demonstrated semantics, and supersedes a blanket rejection of the known creator-role case only.

## Reader usability and companion fidelity

Compress contiguous coordinate runs losslessly into exact inclusive ranges; preserve gaps/irregular coordinates and meaningful empty domain. Do not expose a1..128 enumeration for a simple interval domain. Reduce redundant synthetic parentheses while preserving actual expression grouping/fraction/subscript/power boundaries and the original operands. The long generated domain and390px reader must remain usable. These are E2/E4 checks.

The actual source companion.rs link yields renderer RSC-010. A copyable chapter containing the complete executable Rust source is an acceptable EPUB route, with the real .rs still shipped in the package and honest source/HTML links. Keep reader navigation working in both editions. Test that extracted displayed code equals the runnable source byte-for-byte, avoiding a drifting second copy. Do not use an unguarded include helper that breaks the documented CLI source context. Explain the route and remaining edition limitations in the guide/matrix.

Return in the existing closing-report, explicitly identify initial plus iteration01, preserve actual raw failed EPUBCheck findings and changed metadata strategy. E1–E6 stay open until independent CDC verification; no accepted work is invalidated because no first candidate has been returned yet. This is first actual refinement pass, not a reset of the five-iteration ceiling.
