# `delvec::compiler::authored::frames`

The reference page for `crates/delvec/src/compiler/authored/frames.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../../compiler.md#5-diagnostics-catalog). A declared frame (spec-0148 §5.2) covers its function's own Space clauses that are not read for want of an exact place or block — a target computed when the line runs, or a block a macro argument decides (`frames::covers`, the one answer the judgement of a line, the account of the build and `DW1173` take) — and admits them. What the frame does to the proofs is the region model's (`plan::Frame`): to a walk every cell is impassable and no floor (`DW0311` names the frame), to the shut model every cell may be open (`DW1011` refuses a shut gate whose cells lie in one), and every block it lays may stand in every cell (`mayhold`, read by `DW1047`).

## Diagnostics

### DW1173 — a frame that covers nothing (`compiler::authored::frames`; error; exit 1 at validate, 3 at the build)

| Code | Meaning |
|------|---------|
| `DW1173` | **A frame that covers no clause** (spec-0148 §5.2, §12), validation tier and at the build over the shipped content, over every `frames[]` entry whose function the campaign ships: the function holds no `setblock`, `fill` or `clone` in a read form whose place is computed when it runs or whose block a macro argument decides — every write it holds is read exactly with no frame, or it writes no block. A declared thing that binds nothing. Raised at `/content/frames/<i>/function`. The same pass raises `DW1148` at that pointer for a function the campaign does not ship, and `DW0929` at `/content/frames/<i>/within/<j>` for a place naming neither or both of `region` and `place`. |
