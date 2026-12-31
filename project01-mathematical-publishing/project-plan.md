# Publishing mathematical explanations in mdBook

**Project 01 · v2.3 · Accepted and closed · 30 December 2026**

| Field | Value |
|---|---|
| project | `project01-mathematical-publishing` |
| status | All three arcs integrated. [Independent review](cdc-verification.md) passed. [Duncan accepted Project 01](closing-report.md#operator-decision). All 15 criteria are complete. |
| depends-on | Mathscribe 0.1.0, an mdBook host and, for EPUB, a tested renderer and reader. See [compatibility](design.md#compatibility-and-distribution). |
| blocks | The first documented, independently reproducible mathematical publishing workflow for OTH |
| related | calyau/mathscribe Project 01, calyau/mdbook-plotters Project 01, music-comp/mdbook-fermata, cnbb/open-tone-harmony Chapter 65 |
| source | `calyau/mdbook-mathscribe` integrated `b443cc188ba3570aa04c103b6d450a85abbbb2d1` on GitHub, accepted README follow-up `d5ee16a8b24ab1eddd089203cc25181755ebc38a`. Previous main was `46a5f802d15865c6e8de622aa76b5fc75a6fb913` and founding main was `5bacc9cbe7d8ae73c3539d99c91197bdf8100143`. Original planning sketch `823038e19f1fd3fd7e9963584c565c22bbb99904`. |

## The page we want to write

An author asks when consecutive partials first come within a semitone. Another chapter asks when consecutive partials first round to the same piano key. Let readers skip a derivation or follow it all the way from a sentence to the two frequencies that produced the result. The book author owns the interpretation.

Start with the [embedded C2 definition](design.md#six-fences) in `01-overtones.md`. Write the following in `02-partials.md` in the same directory. The author can introduce the maths wherever the question arises. The [inline reference grammar](design.md#inline-references) and six fence names are agreed for implementation.

````markdown
The first two partials less than {{#ms harmonics param:threshold precision=0}} cents
apart are {{#ms harmonics::first-below coordinate}} and
{{#ms harmonics::first-below next:partial}}. Their separation is
approximately {{#ms harmonics::first-below result:interval}}.

The first two consecutive partials that round to the same piano key are
{{#ms harmonics::first-repeated-key coordinate}} and
{{#ms harmonics::first-repeated-key next:partial}}. Both map to
{{#ms harmonics::first-repeated-key field:midi.name}}
(MIDI note {{#ms harmonics::first-repeated-key field:midi.number}}).

```mathscribe,equation
calculation = "harmonics"
expression = "interval"
```

```mathscribe,worked-example
calculation = "harmonics"
expression = "interval"
at = "first-below"
precision = 2
```

```mathscribe,table
calculation = "harmonics"
caption = "Intervals between neighbouring partials"
columns = ["coordinate", "field:midi.name", "column:interval"]
range = [16, 19]
precision = 2
```

```mathscribe,provenance
calculation = "harmonics"
```
````

Changing `threshold` from 100 to 90 in the authored TOML moves the answer from 17–18 at 98.95 cents to 19–20 at 88.80 cents. Both table versions have the same values. The first repeated key remains 22–23 at F♯6, MIDI 90. This is the acceptance demonstration even if we also allow named comparisons within a page.

## Definition of done

A second author installs a packaged Rust preprocessor, follows its guide and builds the same source book offline in HTML and EPUB with prerequisites cached. Prose, symbolic rules, worked substitutions, first-match statements and accessible tables agree with the same Mathscribe evaluations. The book includes generated and external data, an unrelated subject, literal examples and a reproducible change. Both embedded and external definitions obey the same visibility rule. An author can trace a value to its inputs, find its uses and diagnose bad input using the [author CLI](design.md#author-cli-and-diagnostics). The [guides and skill](#guides-and-skill) lead a new author through a verified build and a meaningful edit. A clean rebuild cannot silently retain an old result. A real reader can reach the mathematical content in each advertised edition.

The [project ledger](ledger.md) preserves the five founding obligations, including the real sibling integration test, and adds the checks exposed by reviewing the finished library. Only independent project reproduction and Duncan’s decision close the project. Release and registry publication are separate.

## Findings from the review

| The sketch assumed or left open | What changes in the proposed design |
|---|---|
| A core file reader | Mathscribe accepts text and a host resolver. The plugin owns the book root, path policy, bytes, labels and diagnostics. |
| A dotted name identifies a selection and a field | A raw path such as `midi.name` already contains a dot. Use typed selectors for parameters, the selected coordinate, current or next fields and derived results. No legacy parser is required for an unshipped sketch. |
| A shared run for a whole build | mdBook invokes a preprocessor per renderer. Share captures inside an invocation. Compare equivalent runs across processes using stable logical paths, inputs and effective settings. |
| An equation and worked result cover the library | Publish the selection rule itself. Exercise replay, explicit emptiness, precision, provenance, hidden successors, generated domains, tied values and independent applications. See [book exercises](design.md#the-exercise-book). |
| Renderer success proves a usable edition | Inspect the actual HTML, EPUB package, local links, mathematical markup and reading experience. See the [rehearsal](design.md#what-was-rehearsed). |
| The figure plugin is ready | At founding review its main90e6077 was a starter. Arc03 later independently archives/installs functional local86db201 and closes the original P4 real paired check in both orders; no sibling mutation or criterion revision was used. |

## Roadmap

| Arc | Usable outcome and destination | Actual inputs and exit evidence |
|---|---|---|
| **01 · One equation in a real book** | A Rust binary, documented `book.toml` entry and nested HTML sample in the source checkout. Run one generated equation first, then add embedded definitions, directory discovery, two-pass resolution and C2 JSON. Start the first guide and skill. | Start with the pinned local core, mdBook 0.5.4 and a new source branch from clean main. Prove both paths with the actual subprocess. Test renderer negotiation, code boundaries, nested README, containment, literal preservation, forward references, disjoint IDs and rejected shadowing. |
| **02 · One calculation, many readings** | Add typed inline references, numerical and selected worked rows, selection statements, tables, comparisons, explanations of provenance and the HTML exercise book. Build the debugging CLI on the same resolver. Grow the guides with the examples. | Requires Arc 01’s positions, resolver and route to HTML. Rebuild after the real edit, replay and data changes. Compare semantics, markup, CLI traces, use sites, cache counts and a signed-off first-use example. Check every exercise in the [coverage map](design.md#the-exercise-book). |
| **03 · Offline editions and distribution** | Package the plugin, reproducible example book, edition styles, tested guides, wayfinding skill, renderer matrix and evidence for an independent consumer. Exercise both preprocessors together. | Requires an accepted HTML workflow. Test actual EPUB output and a text alternative, a real reading system, changed data, nested paths, offline rebuild and install from the archive. The real sibling is a prerequisite for the joint test only. |

**First usable increment.** From a fresh book build one equation for the generated `ideal.toml` in `src/part1/README.md`. Keep a literal copy in a four-backtick teaching example. Verify that the real HTML shows one typeset equation and one intact code listing. This isolates the preprocessor contract before file-backed data or more syntax enters the picture. The [opening checks](design.md#opening-checks) provide the starting fixture.

## Boundaries and decisions

- Mathscribe owns parser, arithmetic, data validation, selection, precision, notation and operand origins. This plugin owns Markdown, host resolution, author diagnostics, edition rendering and accessibility. Plots belong to the [sibling project](https://github.com/calyau/mdbook-plotters). Both read the shared external calculation independently in either order.
- No second expression language, arbitrary Rust execution in the plugin, shell directives, filesystem access outside approved roots, remote math service or chart engine. No new music policy or changes to OTH or the library. The sensor reduction example is a Rust companion exercise. A declarative reduction syntax would need its own design.
- **Agreed.** Native TOML in a `mathscribe,define` fence or shared file, [one directory rule](design.md#where-a-calculation-is-visible) with no implicit shadowing, comma-qualified display fences, and `#ms` with explicit selectors (Option E). These replace the file-path directives in the v1.1 proposal. The same ID works before and after extraction.
- **Settled through Arc 02.** External discovery defaults to one `maths/` directory component, mdBook 0.5.4 HTML is the host, named scalar variants and check/list/explain/references are implemented with documented source-context limits. Arc03 settles EPUB as native MathML plus same-object visible structural reading, actual0.5.4 renderer and explicit bounded finishing, with independent EPUBCheck/named-reader evidence. Keep support claims tied to demonstrated results.

## Guides and skill

Write for someone editing an mdBook chapter. Each guide should answer a practical question about using `mdbook-mathscribe` correctly. Teach only the native TOML needed to run the example. Link to the [Mathscribe guides](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147/docs/guides) for schema details, mathematical semantics, numerical methods and Rust APIs. Keep the companion Rust investigations separate from the author’s path.

In the source checkout, build out `docs/guides/` as features land. Reuse one small book, *Between the harmonics*, across the tasks. The first four source guides landed across Arcs01–02 and are completed in Arc03 alongside the fifth publication guide. All5 skill/guide routes are independently consumed from the clean installed package.

| Current guide | What an author can do |
|---|---|
| `01-first-book.md` | Install and configure the plugin, build a minimal book with a definition and an equation, then verify the definition disappears and the equation renders. Show how to print a literal example. |
| `02-writing-a-chapter.md` | Insert `#ms` in prose, choose the right display fence, use units once, set precision and tell a selected result from a fixed value. Change the threshold and check what moves on the page. |
| `03-sharing-calculations.md` | Reuse a definition from a sibling page, move it into a shared file, rebase its data path and verify the same results. Demonstrate a scope collision and its repair. |
| `04-checking-a-book.md` | Trace a surprising number with the CLI, find affected chapters, fix a broken reference and rebuild. Check rendered text, tables, links, accessibility and which inputs ship in each supported edition. |
| `05-publishing-and-sharing.md` | Install an extracted clean archive offline, build/finish both editions on new paths, repeat meaningful edits, inspect the named reader/layout matrix and stage the actual sibling alone/both orders with explicit limits. |

Give each task complete copyable Markdown and commands, the relevant file layout, expected output and a common mistake with its correction. Check examples against the actual binary. Keep renderer-specific advice limited to combinations we have verified.

Use the [core skill](https://github.com/calyau/mathscribe/blob/d11eb10090bcd088b8a8013c26255ede0318c147/skills/mathscribe/SKILL.md) as a structural example. Keep `skills/mdbook-mathscribe/SKILL.md` short, with metadata, a task-to-guide table linked via `../../docs/guides/`, key conventions and checks. Point authors to the recipes from the README too. Add links as targets land. At close, follow the skill from a clean checkout and the instructions from an independent installation.

## Workflow and authority

The following paragraph preserves the original planning posture; the later explicit per-arc Autonomous authorizations govern the completed execution.

Duncan requested a planning review and preparation for exercising the completed library in a book. Sofie (CDC) reviewed the draft, reconciled the API and assembled a disposable rendering rehearsal. The two-contributor workflow remains the default. CDC prepares plans and independently reviews CC’s implementation. Duncan relays assignments and retains scope, integration, release and final acceptance decisions. No implementer is assigned by this revision. When the design and first arc are agreed, open the arc plan, ledger and first slice in this planning worktree. Keep executable deliverables and user docs in source, preserve issued prompts and record independent checks in `cdc-verification.md`. Require fresh composition evidence at arc and project scale. Keep disputed changes open for Duncan. The rehearsal does not close a row or authorise an implementation run.

## Arc 01 execution authorization

Duncan requested: “let’s commit and push the planning branch, and then let’s dive into Arc 01 in Autonomous Mode, same models and settings as we used for mathscribe, all the way through without pausing unless we hit issues”. Planning v1.2 was committed and pushed at `bd7c41bcfb13d8ac68229c36c5456b7c81e6124b` before execution. This supersedes the founding human-relay/no-implementer wording above for local Arc 01 execution only.

| Role | Approved provider/model/settings | Actual context and ownership |
|---|---|---|
| CDC | OpenAI gpt-6.1-sol, high | `/root/cdc`: planning/index owner and independent slice verifier |
| CC | OpenAI gpt-6-luna, high | Fresh implementing context; sole source/index mutation owner during assignments |
| Independent composition CDC | OpenAI gpt-6.1-sol, high | `/root/cdc/composition`, completed fresh gate and correction recheck in `cdc-verification.md` |

These are the explicit Mathscribe settings Duncan carried forward; their source is `../mathscribe/.worktrees/planning/project01-calculations/project-plan.md`, Arc 01 authorization. Two-Contributor Workflow, Autonomous/Expedited execution, local commits, preserved numbered prompts, independent slice checks, five-iteration limit and slice/arc retrospectives apply. Dedicated source worktree `.worktrees/arc01`, branch `feature/first-equation`, starts from clean main `5bacc9cbe7d8ae73c3539d99c91197bdf8100143`. Canonical planning remains `.worktrees/planning` on orphan `planning`. Local changes trigger no external CI. Further push, PR, merge, publication, default-branch edits and Arc 02 are outside authority.

Preflight refreshed the stale dependency availability assumption: cached registry `mathscribe =0.1.0` is now published and its `.cargo_vcs_info.json` identifies `d11eb10090bcd088b8a8013c26255ede0318c147`. Use the registry dependency and offline Cargo directly; no sibling path patch is needed. Rust `+1.95.0`; host `/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook` is verified v0.5.4. Scope remains the v1.2 Arc 01 outcome; discovery details are selected at arc opening in the arc plan. Main and other repositories remain protected.

## Arc 01 local outcome

Arc 01 is independently closed at source `a8ba1382c10ef15a3e21494a81eea3324388e67e` on local branch `feature/first-equation`, source worktree `.worktrees/arc01`. The [closing report](arc01-first-equation/closing-report.md), [fresh independent gate](arc01-first-equation/cdc-verification.md), [arc ledger](arc01-first-equation/ledger.md) and [retrospective](arc01-first-equation/cdc-retrospective.md) reconcile all three slices, 15 child rows and seven amended arc rows. Original delivery commits f70d3c4/fcf5fa4 were followed by a focused a8ba138 remediation after actual 0.4 Book.sections bypassed the intended version diagnostic. The failed gate and its corrected evidence are preserved; the same fresh reviewer accepted the final candidate.

A second author can install the local Rust preprocessor against published registry Mathscribe 0.1.0 and build generated/C2 equations in nested mdBook 0.5.4 HTML chapters. Native embedded and external TOML share physical directory visibility; extraction/promotion preserves references and results. Bounded source/private-input resolution, forward references, rejected collisions, literal/metadata preservation and actionable failure paths are independently reproduced. Both shipped guides and the wayfinding skill are in source. All 18 tests and Rust checks pass; the real unsupported 0.4.52 host now gives the required/received corrective version message.

P1 is done. P6/P7/P12/P15 have their Arc 01 portions reproduced while later-arc obligations stay open. Remaining project rows retain their full original guarantees, including actual sibling composition, many readings/CLI/replay behavior, EPUB, independent packaged consumer and Duncan's final project decision. The roadmap needs no new capability arc. Local Arc 01 authority is complete: no Arc 02 open set or implementation, no main integration and no further remote/release action is implied.

## Arc 02 execution authorization

Duncan requested: “let’s push both the feature and planning branches, and then let’s dive into Arc 02 in Autonomous Mode, same models and settings as Arc 01, all the way through without pausing unless we hit issues”. Root/operator relay atomically pushed and verified feature/first-equation `a8ba1382c10ef15a3e21494a81eea3324388e67e` and planning `451245ebaf28e05b4d5929c37dd390f2740e8746` before this execution. This supersedes Arc 01’s former no-Arc-02 boundary only for local Arc 02 execution.

| Role | Approved provider/model/settings | Ownership |
|---|---|---|
| CDC | OpenAI gpt-6.1-sol high | `/root/cdc`, plans/index and independent slice review |
| CC | OpenAI gpt-6-luna high | Fresh implementing context for headroom, sole source/index owner during assignments |
| Independent composition CDC | OpenAI gpt-6.1-sol high | Fresh no-history context at the final arc gate |

Two-Contributor Autonomous/Expedited execution carries forward, including local commits with both existing co-author trailers, preserved prompts/iterations, five-iteration ceiling, independent slice and fresh composition gates, per-slice/arc retrospectives and project bubble-up. Dedicated new source branch `feature/many-readings`, worktree `.worktrees/arc02`, starts clean from accepted a8ba138. Arc 01’s source and main `5bacc9c` remain protected. Canonical planning stays orphan `planning` in `.worktrees/planning`. The endpoint includes the complete Arc 02 roadmap/design, iterations/remediation and local closure. No further push, PR, merge, tag, release/publication, main/other-repo edits or Arc 03. No local commit triggers external CI.

Use Rust +1.95.0, registry Mathscribe =0.1.0 (provider d11eb10) and actual mdBook 0.5.4 at `/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook`. The default mdbook remains 0.4.52; its corrective rejection is a retained real-host gate. Arc opening selects the proposed variants and CLI shapes in the arc plan; existing confirmed syntax, one directory rule and arithmetic ownership are binding. Keep source docs/examples/skill with each useful increment, supporting records compact and role/evidence separation intact.

## Arc 02 local outcome

Source `feature/many-readings` at `46a5f802d15865c6e8de622aa76b5fc75a6fb913` completes the authorized local arc. Four child slices/24 rows and all nine arc rows independently close. The [fresh no-history composition gate](arc02-many-readings/cdc-verification.md) and [arc retrospective](arc02-many-readings/cdc-retrospective.md) record installed actual0.5.4 consumers,55 all-target tests/strict gates, independent full-domain numerical oracles, actual source/input edit and restore, immutable replay/counters, complete HTML exercise book, linked runnable companion, shared CLI and all four guide/skill routes. Actual0.4.52 retains the version-specific correction. Preserved failed findings and corrected intake follow-through are explicit, not erased.

The project ledger closes P2/P6/P7/P8/P9/P10/P12/P13/P14, while P1 remains accepted from Arc 01. P3/P4/P5/P11/P15 retain edition/reader, packaged and real sibling, project/operator and later guide obligations, with current HTML portions separately evidenced. The original three-arc roadmap remains unchanged. Arc 03 is unopened. No further remote update, integration, release or other-repository change occurred or is authorized by this closure.

## Version History

- v1.0 · 2026-12-29 · Initial roadmap from the OTH authoring experiments. See the [project ledger](ledger.md).
- v1.1 · 2026-12-30 · Reviewed the original vision against Mathscribe 0.1.0 and real mdBook builds. Replaced the assumed core reader and untyped shorthand in the proposal, specified the three arcs’ inputs and exits, retained the sibling requirement and added measurable coverage. No implementation or acceptance status changed.
- v1.2 · 2026-12-30 · Recorded Duncan’s authoring decisions, the CLI proposals and the guide and skill deliverables. Added prospective checks P12–P15. No arc opened or acceptance granted.
- v1.3 · 2026-12-30 · Arc 01 opening: recorded Duncan’s Autonomous Mode endpoint, carried-forward role settings, dedicated feature worktree and verified published dependency; no roadmap expansion.

- v1.4 · 2026-12-30 · Arc 01 closed locally at a8ba138 after all three child closures, fresh independent correction acceptance, complete retrospectives and project bubble-up. The original host-version promise was repaired without changing the roadmap or authorizing Arc 02.

- v1.5 · 2026-12-30 · Opened authorized local Arc 02 after verified pushes, recorded carried-forward role choices and new source branch/worktree. Arc 03 remains outside authority.

- v1.6 · 2026-12-30 · Arc02 Slices01/02 independently closed locally at5344c48 after preserved corrections; shared-value/view/domain and author literal paths reproduced, Slice03 CLI active. Project rows remain open pending complete arc composition.

- v1.7 · 2026-12-30 · Arc02 Slice03 author CLI independently closed locally at fcf4a64; final transfer/evidence slice active. Full arc composition and project obligations remain open.

- v1.8 · 2026-12-30 · All Arc02 children independently closed locally through46a5f80; fresh independent composition gate active. Complete arc/project bubble-up remains pending that gate.

- v1.9 · 2026-12-30 · Arc02 locally closed at46a5f80 after fresh independent composition, complete retrospectives and full scoped project ledger walk. Ten project rows done, five retain their full remaining guarantees; no Arc03/integration/release authority added.

## Arc 03 execution authorization

Duncan requested “let's get everything merged to main and then push main and planning, and then let's dive into Arc 03 in Autonomous Mode, same models and settings as Arc 02, all the way through without pausing unless we hit issues”. Root fast-forwarded main through Arc02 and atomically pushed/verified main46a5f802d15865c6e8de622aa76b5fc75a6fb913 and planning a6c00bfba335b4dbaf85dc31f3c1bad39259346b. This supersedes the former no-Arc03 boundary for local Arc03 only.

CDC `/root/cdc03` uses OpenAI gpt-6.1-sol high; CC is fresh OpenAI gpt-6-luna high; final independent composition is fresh no-history OpenAI gpt-6.1-sol high. Same authorized Two-Contributor Autonomous/Expedited, five-iteration limit, preserved prompts, local commits with adjacent Codex/Billo AI trailers, slice/arc retrospectives and project bubble-up apply. Source `.worktrees/arc03` / `feature/offline-editions` starts clean46a5f80. CDC owns planning/index; CC solely owns source/index while assigned. Root coordinates actual reader GUI evidence. No further push/merge/PR/tag/publication, main or sibling mutations or project-final acceptance. Endpoint is full local Arc03 closure. Local commits trigger no external pipeline.

Use Rust+1.95.0, registry Mathscribe=0.1.0 and mdbook-preprocessor=0.5.4, real mdbook/mdbook-epub0.5.4 in mdbook-fermata/.tools/bin. Actual sibling source pin86db201c8dedf670dd8c0c7b634421659ae1e2f6 is functional; use isolated git archive, never modify sibling. Root made W3C EPUBCheck5.4.0 available locally and owns actual reader support. Native MathML + readable text projection and an installed archive-finishing command are selected at arc opening under the documented edition decision; these preserve library arithmetic and address known upstream archive metadata omissions. No upstream renderer/library change is authorized.

- v2.0 · 2026-12-30 · Opened Arc03 after requested main integration/push; complete original offline edition/distribution/reader/paired consumer scope and explicit settings carried forward.

## Arc03 local outcome

The full authorized local Arc03 outcome closes at clean source `b443cc188ba3570aa04c103b6d450a85abbbb2d1`, feature/offline-editions. All3 children/18 rows and7 arc rows are done after the [fresh independent no-history composition gate](arc03-offline-editions/cdc-verification.md), final [closing report](arc03-offline-editions/closing-report.md) and [retrospective](arc03-offline-editions/cdc-retrospective.md). The reviewer passed source composition; parent then completed final record reconciliation transparently.

Actual archive-only installed consumers build HTML/EPUB with real0.5.4 tools; bounded explicit finishing and independent EPUBCheck produce valid native/readable editions. The51-member .crate and130 registry origins,63 current tests/strict Rust/companion gates, full-domain source/input/restoration oracles, actual sibling86db201 alone/both orders, all21 shell recipes/four copied Markdown examples and genuine named reader/edit/screen/print countercase checks are independently reproduced. Original print/metadata/package/tutorial failures and corrections remain recorded; no capability or row was dropped. Wider reader/neighbor/replay observations are expressly retained where applicable, not represented as newly executed by every reviewer.

The complete15-row project walk preserves all criteria. P3/P4/P11/P15 now close; prior10 done rows remain accepted with current preservation. **P5 remains open for separate whole-project independent acceptance and Duncan's decision.** The original three-arc roadmap needs no new capability arc. Main remains46a5f80 after its earlier authorized integration/push; Arc03 source and later planning are local. No further integration, remote update, PR/tag/publication, core/sibling/OTH change, global install, personal-library action or whole-project acceptance occurred.

- v2.1 · 2026-12-30 · Closed Arc03 locally at b443cc1 after fresh complete composition and final records; all15 project rows reconciled,14 done/P5 open, original roadmap/authority preserved.

## Whole-project review

Main advanced from `46a5f80` to `b443cc1` and was pushed with planning `67a88ad`. The independent reviewer assessed the integrated implementation and the original P1–P15 obligations. The [closing report](closing-report.md) records the package identities, additional author study, README follow-up and review boundaries. The [retrospective](cdc-retrospective.md) follows up on all three arcs. Duncan subsequently accepted the project. P5 is complete.

- v2.2 · 2026-12-30 · Integrated Arc 03, recorded the independent project verdict and verified the separately requested README capture.
- v2.3 · 2026-12-30 · Recorded formal acceptance of `d5ee16a` and closed P5. Release preparation follows project closure.
