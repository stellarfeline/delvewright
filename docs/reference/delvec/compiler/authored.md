# `delvec::compiler::authored`

The reference page for `crates/delvec/src/compiler/authored/mod.rs`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../compiler.md#5-diagnostics-catalog). Content a campaign writes in the game's own form (spec-0144) is judged here; the codes are shared by every door it comes through, and each door's arm is stated in its row. The classes a write is judged by (`none`, `store`, `call`, `space`, `bodies`, `holdings`, `harm`, `engine`, `server`, `any`) are `authored::WriteClass`.

## Diagnostics

### DW1148–DW1149 — authored content (`compiler::authored`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1148` | **An id in authored content, in `run` or in `components` that no pinned registry holds and the campaign does not ship** (spec-0144 §10), validation tier. The component arm: a key of a stack's `components` that, read by `authored::components::key` (`!` dropped, `minecraft:` taken when no namespace is written), is not a component of the pinned `data_component_type` registry (`compiler::registry::pinned`); raised at the key's pointer, naming the registry entries whose names contain the key's or are contained in it. |
| `DW1149` | **An authored write that reaches the proof model** (spec-0144 §10), validation tier: a clause, an enchantment effect, an advancement reward or a stack component whose class is `space`, `bodies`, `holdings`, `harm` or `any`. The component arm: a key of a stack's `components` whose class in `crates/delvec/data/item-components-1.21.11.tsv` is not `none`, or that no row classes (`any`), `!<id>` judged as a write of `<id>`; raised at the key's pointer, naming the table and the row or its absence. |
