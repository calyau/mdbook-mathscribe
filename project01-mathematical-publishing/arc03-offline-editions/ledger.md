| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | Offline edition slice independently closes | Review S01 rows and actual editions | correctness-grade | Arc03 | done | [S01 CDC](slice01-offline-publication/cdc-verification.md) · reproduced |6/6; E4 reclosed by S03 at b443cc1 |
| A2 | Packaged paired consumer slice independently closes | Review S02 rows including both actual sibling orders | correctness-grade | Arc03 | done | [S02 CDC](slice02-packaged-composition/cdc-verification.md) · reproduced | 6/6 rows d9cd0b81 |
| A3 | Author routes slice independently closes | Review S03 guide and skill routes | correctness-grade | Arc03 | done | [S03 CDC](slice03-author-routes/cdc-verification.md) · reproduced |6/6 b443cc1 |
| A4 | Publication package is valid and usable | EPUBCheck, native declarations, links/IDs/spine, reader/alternative, responsive HTML | correctness-grade | Arc03 | open | pending | |
| A5 | Actual packaged/offline consumers and edits compose | Archive install, both renderers, threshold and data edits, sibling alone/both orders | correctness-grade | Arc03 | open | pending | |
| A6 | Fresh independent assembled gate and full preservation | No-history approved CDC reproduces frozen source and judges retained evidence | correctness-grade | Arc03 | open | pending | |
| A7 | Honest closure and project bubble-up | All rows/children, retrospective, project ledger and remaining gates | correctness-grade | Arc03 | open | pending | |
