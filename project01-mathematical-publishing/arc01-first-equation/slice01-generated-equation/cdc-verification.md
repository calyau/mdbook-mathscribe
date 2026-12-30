# Slice 01 · CDC verification

**Accepted locally · 30 December 2026**

Actual reviewer `/root/cdc`, OpenAI gpt-6.1-sol high; implementer `/root/cdc/cc`, gpt-6-luna high. Reviewed assignment `cc-prompt.md` and source `f70d3c4c01549d5707cb9ed9d5505bbdd0d77258` on clean `feature/first-equation`. No implementation authored by this reviewer. All six opening rows and all six CC closing dispositions are accounted for.

## Reproduced evidence

From `.worktrees/arc01`, independently ran `cargo +1.95.0 fmt --check`, `cargo +1.95.0 check --offline --locked`, `cargo +1.95.0 test --offline --locked` and `cargo +1.95.0 clippy --offline --locked --all-targets -- -D warnings`; all passed, eight real-binary integration tests including actual mdBook 0.5.4 HTML. Cargo metadata confirmed registry `mathscribe 0.1.0` and `mdbook-preprocessor 0.5.4`, without path patch.

A separate direct subprocess fixture used a nested-output/source-path distinction, Unicode/CRLF prefix, a longer literal fence containing deliberately invalid Mathscribe text, list-continuation and blockquote controls. Success preserved unrelated bytes; invalid containers returned nonzero with empty stdout and located errors. XML parsing verified the actual fraction numerator `(n+1)`, denominator `n`, and logarithm subscript 2. The first reviewer check expected an unnecessarily exact grouping string; corrected the reviewer oracle to XML tree/text inspection, with no product change.

Followed the guide independently with a unique scratch root: locked offline `cargo +1.95.0 install mdbook --version 0.5.4 --root ... --target-dir ...`, then the plugin’s `install --path .` into the same isolated install root, copied the source book and ran that installed host/plugin. Both installs and fresh HTML succeeded; one live MathML equation and one literal teaching fence were inspected. Existing system binaries were preserved. The host’s locked install emitted a yanked-transitive-version warning but completed; no compatibility or release claim beyond this successful local build is inferred.

Read all changed Rust, tests, docs, skill and sample sources, manifest and relevant lock/dependency projection. The source fixture matches the provider’s ideal.toml unchanged. Original source was starter README/LICENSE, so there is no inherited runtime behavior to regress.

| Row | Verdict and independently reproduced witness |
|---|---|
| S1 | done: required Rust checks, registry metadata and renderer/argument/protocol tests |
| S2 | done: real host build, XML inspection and source_path/nesting/metadata subprocess test |
| S3 | done: malformed/unsupported/strict options/name/path failures, nonzero + empty stdout |
| S4 | done: longer literal, code spans, comments, indented listings, adjacent fences, Unicode/CRLF and container controls |
| S5 | done: disjoint different expressions, ancestor/same-scope collisions, sibling nonvisibility, safe config, bounds and symlinks |
| S6 | done: actual isolated guide install/build replay and valid README/skill links |

## Findings, limits and bubble-up check

No blocking source finding remains. Before return, CC repaired the parser-container hypothesis and reserved-selection diagnostic under the existing assignment; final source and tests include both. CC disclosed reading recovery after dependent edits. The missing preflight order is a process failure, preserved in its report; required text was recovered before final self-review and independent code verification found no contract gap. It does not become a fabricated compliant preflight.

The generated-equation capability is delivered on the dedicated local branch; main and remotes are untouched. Artifact inventory “none” matches the diff: only intended source/docs/tests and canonical close records, with disposable build roots. HTML only, no embedded/C2 claim yet, no persistent cache or future display operations. Arc-plan decomposition and scope need no change. Slice 02 can now implement the remaining Arc 01 capability. See the retrospective for the targeted intake follow-through.
