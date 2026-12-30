# Slice 02 · CDC verification

**Accepted locally · 30 December 2026**

Actual reviewer `/root/cdc`, OpenAI gpt-6.1-sol high; implementer `/root/cdc/cc`, gpt-6-luna high. Reviewed `cc-prompt.md` against accepted baseline f70d3c4 and clean final `fcf5fa49e72ca7f880e8e415817323c5cd2c56cd` on `feature/first-equation`. No source repair was authored by this reviewer. All seven opening rows and CC proposed dispositions are accounted for.

## Independent execution and source inspection

Ran `cargo +1.95.0 fmt --check`, `cargo +1.95.0 check --offline --locked`, `cargo +1.95.0 test --offline --locked` and `cargo +1.95.0 clippy --offline --locked --all-targets -- -D warnings`. All pass: 18 tests, consisting of one production-resolver unit, eight retained protocol integrations and nine scoped integrations. Both real-host tests run mdBook 0.5.4 with the actual binary. Reviewed all changed application code, tests, docs, skill and example text; unchanged manifest/lock and complete C2 fixture were checked through dependency/byte identity and production ingestion, not a claim to reread every JSON payload as prose.

A separate production-subprocess fixture filled out ancestor collision combinations, compared their diagnostics under reversed chapters, exercised disjoint embedded IDs with different 1200/2400 multipliers, and referenced both of two IDs in one page. Original tilde fences, two-space indentation and CRLF/Unicode worked. MathML was parsed as XML and checked at the relevant expression nodes. No product change was needed.

Installed this source through locked offline Cargo into a new private root. Reused the independently installed unchanged mdBook 0.5.4 host from Slice 01. Executed every shell block from the actual sharing guide in a fresh copied source book: embedded build, extraction/rebasing, promotion/rebasing, intentional collision, repair and private input relocation. All MathML `cmp` comparisons pass. Collision exited nonzero and named both sources and scope; repair built. Inspected final XML, absence of private JSON in output, and retained explanatory prose in definition.html after the live definition disappeared. First-book links/configuration and skill task routes point to existing deliverables.

| Row | Reproduced disposition |
|---|---|
| T1 | done: same-file/later-sibling/reversed uses, multiple referenced IDs, original-span deletion and outer literal preservation |
| T2 | done: all origin classes, equal/ancestor conflicts and disjoint scoped identities; separate matrix and chapter-alias test |
| T3 | done: unchanged C2 bytes/digest/labels, defining-file base, valid exact 1 MiB and one-byte-over, missing/nonregular/escape/root controls and actual private-output build |
| T4 | done: actual guide extraction/promotion/private move with unchanged equation references and identical MathML; invalid changed data fails then restored data succeeds |
| T5 | done: original CRLF/Unicode TOML span, useful parse cause, renderer/use/definition context, data fields/rows/coordinates, cycles/arithmetic, and rejected-target/payload redaction |
| T6 | done: all retained protocol/metadata/source_path/literal/container tests plus new two-pass controls and generated+C2 HTML |
| T7 | done: installed binary and fresh consuming book execute current guides; README and skill links checked; both C2 reader pages have useful prose |

## Findings, limits and bubble-up check

No blocking finding remains. Review during self-check exposed missing renderer context and loss of the safe TOML diagnostic cause; CC repaired both before final commit. The exact raw-body mapping, core Resolve sanitization, deterministic complete-set collision check and root containment were inspected directly, not inferred solely from green tests.

Definition files/directory symlink aliases are explicitly unsupported; safe chapter aliases share canonical definition identity. This implementation choice is documented and preserves one physical scope rule. No persistent cache, future view operation, inline reference, author CLI, EPUB or packaging claim was introduced. The development real-host test accepts `MDBOOK_054`; its local fallback is the verified host path, so another developer must provide the supported host prerequisite explicitly. Broader portability/distribution is still Arc 03.

The artifact inventory “none” matches intended committed files and disposable installation/build roots. The slice delivers the arc’s remaining embedded/C2 and sharing capability; no promised item was silently dropped. The prior intake recommendation was followed before edits. No structural arc-plan amendment is required. Both slices are ready for fresh independent arc composition; this slice verdict does not replace that gate.
