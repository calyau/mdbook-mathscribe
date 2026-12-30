# Slice 03 · CDC verification

**Accepted locally · 30 December 2026**

Reviewer `/root/cdc`, OpenAI gpt-6.1-sol high; implementer `/root/cdc/cc`, approved gpt-6-luna high. Reviewed complete two-file delta from fcf5fa4 to clean `a8ba1382c10ef15a3e21494a81eea3324388e67e` on feature/first-equation and the current prompt/K1–K2 ledger/CC report. No reviewer-authored source repair.

The changed boundary first decodes upstream PreprocessorContext plus raw JSON, checks version/renderer and only then consumes raw JSON as upstream 0.5.4 Book. No 0.4 Book schema or permissive compatibility alias was introduced. Existing processing and final buffered serialization remain unchanged.

Independently ran fmt --check, check --offline --locked, test --offline --locked and clippy --offline --locked --all-targets -- -D warnings with cargo +1.95.0. All pass, all 18 retained tests. The actual default `/Users/oubiwann/.cargo/bin/mdbook` verifies v0.4.52; with current plugin and a fresh copied example its build exits 101, stdout zero bytes, and stderr says exactly `requires mdBook 0.5.4, received 0.4.52`, without missing-items internals. The actual verified mdBook 0.5.4 host builds the copied example to a different fresh output root; XML parsing finds one MathML fraction in each generated/C2 page. Separate direct binary invocations reject true sections-shaped 0.4 with the version message and malformed 0.5 sections/string-items payloads with the supported-Book error, all atomically. One extra reviewer check initially expected an unprescribed error-context label; inspected the actual source label and corrected the reviewer assertion, without a product change.

| Row | Reproduced disposition |
|---|---|
| K1 | done: genuine 0.4 sections fixture and actual old-host build reject with required/received versions before Book decoding; nonzero/empty stdout |
| K2 | done: full 18-test suite/Rust gates and fresh actual 0.5.4 generated+C2 HTML preserve supported behavior and malformed-input rejection |

Both opening rows and both CC dispositions are accounted for. Artifact inventory “none” matches two intended changed source files and disposable scratch outputs. The original A5 diagnostic promise is now fulfilled at slice level; no 0.4 support, new scope, main edit or remote action. Initial failed independent arc evidence remains preserved and final arc gate is still pending the fresh reviewer's affected recheck. No further structural plan change is needed.
