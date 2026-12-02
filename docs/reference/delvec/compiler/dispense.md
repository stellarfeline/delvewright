# `delvec::compiler::dispense`

The reference page for `crates/delvec/src/compiler/dispense.rs`: a trap's dispenser, fired by a command (spec-0146 §7), and the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../compiler.md#5-diagnostics-catalog).

## What it resolves

For every trap that declares `effect: {dispense: {item, count}}`, over the assembled world (the edited one when a stage-7 script exists), every runtime write (`mayhold::runtime_writes`) and the relight fixtures:

- the **socket**: the cell the trap's anchor names as its `dispenser`, which holds a `minecraft:dispenser`;
- the **facing**: the dispenser's `facing` as the world holds it, else the block's default (`north`);
- the **act**: the entity the item's command form summons, at the centre of the socket plus `offset` of the facing plus `lift` up, moving at `power` along the facing — the numbers of `delvewright_dsl::dispense::shot()`, read from the pinned jar into `crates/dsl/data/dispenser-acts-1.21.11.tsv` (0.7, 0.1, 1.1). The game's scatter is not written (ADR-0006).

The emitter (`emit::trap`) writes the act into `trap_fire_<trap>` and `trap_dispense_<trap>` (see `compiler.md` §3, *trap `dispense`*). The build prints `dispense binding: E trap(s) declare a dispense effect of T; S resolve a dispenser at their socket; B block(s) the mouth cells may hold judged passable` before the verdict, zeroes included.

## Diagnostics

### DW116x — a trap's dispenser fired by command (spec-0146)

| Code | Meaning |
|------|---------|
| `DW1166` | **A trap's dispenser faces a cell a body cannot pass through.** For every trap that declares a `dispense` effect and resolves a socket, every block the cell the dispenser faces may hold — as placed, laid by a runtime write, or set as a relight fixture — is one a body passes through (`blockshape::passes_body`). The shot is placed 0.2 of a block into that cell, as the game's dispenser places it, so a block there takes it before it leaves: a declared act that cannot happen. Build-tier (exit 3). The message names each trap, the dispenser's cell and facing, the cell it faces, the block found and how it comes to be there. Prescription: turn the dispenser to face the lane, or clear the cell it faces (a prefab-library change), or move the write that lays the block. |
| `DW1167` | **A trap's `dispense` effect has no dispenser to fire.** For every trap that declares a `dispense` effect: its anchor's piece names a `dispenser` socket, and that cell holds a dispenser in the assembled world. Without one the trap declared an act that does nothing — the engine fires the dispenser by a command at that cell and nothing else shoots. Build-tier (exit 3). The message names each trap, its anchor and the areas that provide it, or the socket cell and the block it holds. Prescription: give the piece a dispenser facing the lane, joined to nothing, and name its cell as the anchor's `dispenser`; or move the trap to an anchor that has one; or drop the `effect` and say what it was for in the `payload` (`volley`, `damage`). |
