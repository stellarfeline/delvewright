# `delvec::compiler::authored::space`

The reference page for `crates/delvec/src/compiler/authored/space.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../../compiler.md#5-diagnostics-catalog). Space written by a campaign's own content (spec-0148 §4) is judged and read here: a clause of class `space` in a form of §4.1 whose target is named or offset and whose block is a literal state is read, and its account (`Account`) resolves it at the build to the boxes it writes, dated through the `run` that reaches it (`plan::authored_events`).

## Diagnostics

### DW1171, DW1176 — a write at a number, a write past one command (`compiler::authored::space`; error; exit 1 at validate, 3 at the build)

| Code | Meaning |
|------|---------|
| `DW1171` | **A write whose target is a coordinate written as numbers** (spec-0148 §2.1, §12), validation tier and at the build over the shipped line, over every write clause of the four facts in every authored function: a position argument that decides a clause's target, read from its own tokens (`authored::reading`), is every coordinate a number and no name stood for it. Where a piece stands is the build's, so the repair is a name: `{{pos:…}}`, `{{box:…}}`, or `~x ~y ~z` under `execute positioned {{pos:…}} run`. Raised at `<file>:<line>`. |
| `DW1176` | **A `fill` or a `clone` whose box holds more cells than one command may write** (spec-0148 §4.1, §12), build tier, over every read `fill` and `clone`: the box's cells, resolved in the built world, past `max_block_modifications`, which a delve leaves at its default of 32,768 (`space::MAX_BLOCK_MODIFICATIONS`). The game refuses the whole command, so the line writes nothing (`docs/reference/authored-content.md`, the record of U3). The message names the line, the count and the limit. |
