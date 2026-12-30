# Slice 03 · CDC retrospective

**30 December 2026 · `/root/cdc` · source a8ba138**

The focused remediation delivers the original compatibility promise: an actual default 0.4.52 host now explains the required 0.5.4 version before any version-specific Book decoding. Both actual hosts and the true old payload shape were independently checked. Only the input boundary and its regression specimens changed.

The initial Slice 01 recipe recommended decoding the upstream typed context/Book pair and then checking version. That recipe overlooked that Book decoding itself depends on host version, despite the design's recorded sections/items difference. The initial test repeated the mistake by changing only the version label on a 0.5-shaped Book. This was an authoring and proof-design gap, not just an implementer failure. Late CDC checking raised the concrete actual-host case; the fresh reviewer independently confirmed it and correctly left A5 open. Root/operator relay approved the narrow correction without adding old-host support.

The repair separates version selection from payload interpretation and tests competing shapes, so the old implementation cannot pass the corrected oracle. Full tests and both real hosts passed independently. The additional remediation slice and preserved failed gate made the correction traceable without rewriting earlier evidence or weakening acceptance. Pre-edit intake/readback was again completed in order.

For future host-version boundaries, CDC should specify which metadata is readable before choosing the payload decoder and use a real incompatible payload alongside the supported one. The recorded 0.4/0.5 difference was already sufficient; no new investigation or framework change was necessary. This local lesson is carried into the arc retrospective. No further corrective work is indicated by this slice, and the higher-scale gate remains independent.
