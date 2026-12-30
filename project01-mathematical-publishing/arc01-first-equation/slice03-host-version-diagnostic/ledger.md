| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| K1 | Actual mdBook 0.4.52 and true 0.4 Book.sections payload fail with corrective required/received version before Book.items decoding | Production subprocess fixture and actual 0.4.52 build, nonzero + empty stdout | correctness-grade | Fresh A5 composition finding | done | [CDC reproduction](cdc-verification.md) · reproduced | a8ba138 |
| K2 | Actual mdBook 0.5.4 protocol, generated/C2 HTML and failure atomicity remain correct | Retained full suite, Rust checks and fresh actual 0.5.4 build | correctness-grade | Arc 01 preservation | done | [CDC reproduction](cdc-verification.md) · reproduced | a8ba138 |
