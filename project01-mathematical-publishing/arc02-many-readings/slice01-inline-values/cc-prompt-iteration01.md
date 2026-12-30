# CC correction 01 · Slice 01 · Consistent inline link eligibility

Continue approved CC gpt-6-luna high on `/Users/oubiwann/lab/calyau/mdbook-mathscribe/.worktrees/arc02`, feature/many-readings, clean baseline d92329403f946d8d1111193e7aa6aa20286665a1. Initial prompt and S1–S6 contract remain unchanged; this numbered assignment corrects confirmed S4/S6 findings. Source/index ownership returns to you on dispatch. Planning ownership stays CDC except your current closing report. No remote/main/other-repo/Arc03 action. Use require_escalated for repository/build writes.

Required-full before edits: this prompt, current slice-plan.md/ledger.md, cdc-verification.md initial F1/F2, current markdown.rs inline/html_tag implementation and new guide02. Required-section/source queries: relevant link tests in tests/scoped.rs and cached pulldown-cmark0.13.2 LinkType enum plus Link/Text/SoftBreak/HardBreak offset behavior. Retain previously loaded framework/domain/arc contracts; no duplicate blanket intake. Send concise pre-edit readback naming the shared policy and both protected/eligible cases.

## Confirmed production specimens and binding correction

Using a generated `ideal` definition in the root maths folder, CDC independently invoked the actual binary with these chapter contents:

1. `Before {{#ms
ideal param:threshold precision=0}} after` succeeds with100. The equivalent `[{{#ms
ideal param:threshold precision=0}}](https://example.org/) currently fails missing closing braces. Both are ordinary supported label/prose whitespace and must resolve100 while preserving the explicit destination.
2. `- [{{#ms ideal param:threshold precision=0}}](https://example.org/)` currently succeeds unchanged. A live explicit label in a tight list must give the same located unsupported-container error as an ordinary tight/loose list request; no partial stdout. A blockquote label follows the same rule.
3. `<https://example.org/{{#ms}}>` currently errors on an apparent opener. It is an autolink target and must remain byte-identical literal source. Treat email/autolink source as destination text, not an active label.
4. `[{{#ms ideal param:threshold precision=0}}][]` or shortcut `[{{#ms ideal param:threshold precision=0}}]` with the matching reference definition currently transforms the label but leaves the original reference key, breaking the link. These labels also ARE their target lookup keys, so preserve the entire collapsed/shortcut link literally under the existing ignore-link-target policy. Explicit inline destinations and explicit reference-key labels may transform; do not rewrite unrelated link syntax to manufacture compatibility. Document the precise distinction briefly.

Keep literal tight-list code `- ` followed by a code span containing `{{#ms invalid param:x}}`, literal destination `- [label](https://example.org/{{#ms}})`, images and paired/raw HTML protected. Do not turn a broad list/link rejection into a blanket scan that errors on literals. The same source eligibility decision must apply whether Markdown emits Paragraph events (loose list) or omits them (tight list).

**Recommended shape:** classify parser LinkType frames as explicit-label-eligible versus whole-link-protected (autolink/email/collapsed/shortcut and conservative unknown kinds). Label source ranges include SoftBreak/HardBreak when eligible as well as Text; code/image/HTML exclusions stay separate. Use that classification for the tight-container live-opener guard too, rather than excluding all link text. No need for a new DOM parser or dependencies; parser-provided token/range identity controls the decision. A coherent equivalent method is welcome if it meets all cases and keeps unrelated bytes intact.

## Guide correction and proof

Close the two inline-code examples after their complete directives, so the named-comparison and fixed-reference examples render separately. Make the real-edit recipe’s check match what the reader actually sees: reopening the rebuilt page and naming expected values is sufficient; do not describe encoded source-span grep output as decoded reader values or add an undeclared author dependency. Preserve the complete source-edit recipe and core-guide link.

Add focused actual-binary controls for all four link classes above, ordinary/multiline explicit URL and explicit reference-key labels, tight/loose list and quote live label failure, and nearby protected code/destination/image/HTML successes. Inspect actual supported-host HTML for intact explicit links and unchanged implicit links with literal labels, not only returned Markdown. Preserve original CRLF/Unicode positions, metadata, no emitted-output rescan and all27 current tests. Run fmt/check/offline-locked tests/strict Clippy, actual0.5.4 sample and corrected guide replay; unchanged host tools need no reinstall. No new capability, public API, cache change or broad refactor is requested.

Permitted changed files are src/markdown.rs, tests/scoped.rs and docs/guides/02-writing-a-chapter.md. Tell CDC before another source file is needed. Stage explicit filenames and commit locally with the same two co-author trailers. Update canonical closing-report.md with an iteration-labelled section, preserving initial report/results, exact current assignment/source commit, S1–S6 reconciliation, new tests/results and bubble-up. Do not overwrite issued prompts, reviewer findings or historical source identity. Release source ownership at stable return for independent correction review.
