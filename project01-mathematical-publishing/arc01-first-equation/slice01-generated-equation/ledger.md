| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Pinned Rust binary builds from registry Mathscribe and mdBook 0.5.4 protocol | Cargo metadata, check/test/clippy/fmt; supports probes | correctness-grade | Arc 01 | open | | |
| S2 | Nested generated equation works through real host; source path and metadata preserved | Real mdBook 0.5.4 build of sample and subprocess tests | correctness-grade | Arc 01 | open | | |
| S3 | Strict equation options and malformed/unsupported invocations fail atomically and usefully | Negative subprocess tests: stderr, nonzero, empty stdout | correctness-grade | Arc 01 | open | | |
| S4 | CommonMark literals and unrelated Unicode/CRLF spans survive byte-for-byte | Code span/outer fence/indented/adjacent controls | correctness-grade | Arc 01 | open | | |
| S5 | External directory discovery is deterministic, scoped, bounded and contained | Disjoint/ancestor/sibling and file/symlink/size tests | correctness-grade | Arc 01 | open | | |
| S6 | First guide, source specimen, README and skill teach demonstrated workflow | Follow copyable commands and links against actual binary | correctness-grade | Arc 01 | open | | |
